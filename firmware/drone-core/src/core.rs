//! [`Core`]: estimator, cascade, mixer and supervisor behind two calls.

use drone_control::math::norm;
use drone_control::{Cascade, Mahony, Quat};
use drone_imu::ImuSample;
use drone_params as p;
use drone_proto::{Ack, AckCode, Command, State, Telemetry, decode_command, encode_ack};

use crate::calib::GyroCalibrator;
use crate::config::{CASCADE, MAHONY, MIXER, THRUST};
use crate::supervisor::{Drive, Observed, Supervisor};

/// What the board measured for this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    /// Milliseconds since boot.
    pub now_ms: u32,
    /// The IMU reading in the body frame, or `None` if the read failed.
    pub imu: Option<ImuSample>,
    /// Battery voltage, millivolt, if the board measures it.
    pub vbat_mv: Option<u16>,
}

/// The whole flight controller.
#[derive(Debug, Clone, Copy)]
pub struct Core {
    supervisor: Supervisor,
    calibrator: GyroCalibrator,
    estimator: Mahony,
    cascade: Cascade,
    gyro_rad_s: [f32; 3],
    imu_missed: u32,
    imu_seen: bool,
    saturated: bool,
    duty_permille: [u16; 4],
    observed: Observed,
    loop_us: u16,
    ack_seq: u16,
    bad_frames: u32,
}

impl Default for Core {
    fn default() -> Self {
        Self::new()
    }
}

impl Core {
    /// Power-on state: disarmed, motors off, gyro not calibrated.
    pub const fn new() -> Self {
        Self {
            supervisor: Supervisor::new(),
            calibrator: GyroCalibrator::new(),
            estimator: Mahony::new(MAHONY),
            cascade: Cascade::new(CASCADE),
            gyro_rad_s: [0.0; 3],
            imu_missed: 0,
            imu_seen: false,
            saturated: false,
            duty_permille: [0; 4],
            observed: Observed {
                now_ms: 0,
                imu_ok: false,
                calibrated: false,
                level: false,
                still: false,
                cos_tilt: 1.0,
                vbat_mv: None,
            },
            loop_us: 0,
            ack_seq: 0,
            bad_frames: 0,
        }
    }

    fn sense(&mut self, inputs: &Inputs) {
        match inputs.imu {
            Some(sample) => {
                self.imu_missed = 0;
                self.imu_seen = true;
                self.calibrator.add(sample.gyro_rad_s);
                if let Some(bias) = self.calibrator.bias() {
                    let g = sample.gyro_rad_s;
                    self.gyro_rad_s = [g[0] - bias[0], g[1] - bias[1], g[2] - bias[2]];
                    self.estimator.update(self.gyro_rad_s, sample.accel_g, p::DT_S);
                }
            }
            None => self.imu_missed = self.imu_missed.saturating_add(1),
        }
        let q = self.estimator.attitude();
        let [roll, pitch, _] = q.to_euler();
        self.observed = Observed {
            now_ms: inputs.now_ms,
            imu_ok: self.imu_seen && self.imu_missed < p::IMU_FAULT_TICKS,
            calibrated: self.calibrator.bias().is_some() && self.estimator.is_seeded(),
            level: roll.abs() < p::ARM_LEVEL_RAD && pitch.abs() < p::ARM_LEVEL_RAD,
            still: norm(self.gyro_rad_s) < p::ARM_STILL_RAD_S,
            cos_tilt: q.cos_tilt(),
            vbat_mv: inputs.vbat_mv,
        };
    }

    /// One control tick, every `drone_params::LOOP_PERIOD_US`: the duty of M1 to M4 in thousandths.
    pub fn tick(&mut self, inputs: &Inputs) -> [u16; 4] {
        self.sense(inputs);
        let drive = self.supervisor.tick(&self.observed);
        self.duty_permille = match drive {
            Drive::Fly {
                throttle_permille,
                setpoint,
            } if throttle_permille >= p::MOTOR_STOP_PERMILLE => {
                let q = self.estimator.attitude();
                let torque = self
                    .cascade
                    .update(setpoint, q, self.gyro_rad_s, p::DT_S, self.saturated);
                let thrust = f32::from(throttle_permille) / 1000.0 * 4.0 * p::MOTOR_MAX_THRUST_N;
                let mixed = MIXER.mix(thrust, torque);
                self.saturated = mixed.saturated;
                mixed.thrust_n.map(|f| THRUST.duty_permille(f))
            }
            Drive::Test { mask, duty_permille } => {
                self.reset_loops();
                [0u8, 1, 2, 3].map(|i| if mask & (1 << i) == 0 { 0 } else { duty_permille })
            }
            Drive::Off | Drive::Fly { .. } => {
                self.reset_loops();
                [0; 4]
            }
        };
        self.duty_permille
    }

    fn reset_loops(&mut self) {
        self.cascade.reset();
        self.saturated = false;
    }

    /// Apply a command at `now_ms`. Setpoints return `None`; everything else an acknowledgement code.
    pub fn command(&mut self, now_ms: u32, command: Command) -> Option<AckCode> {
        let obs = Observed {
            now_ms,
            ..self.observed
        };
        let ack = self.supervisor.command(command, &obs);
        if self.supervisor.state() != State::Armed && self.supervisor.state() != State::Failsafe {
            // a stop takes effect before the next tick: whoever reads the duties now sees zeros
            if !matches!(self.supervisor.state(), State::MotorTest) {
                self.duty_permille = [0; 4];
            }
        }
        ack
    }

    /// Handle one UDP datagram. Writes the acknowledgement frame, if any, into `reply` and
    /// returns its length (0: nothing to send). Damaged frames are counted and dropped.
    pub fn handle_frame(&mut self, now_ms: u32, frame: &[u8], reply: &mut [u8]) -> usize {
        let Ok((seq, command_type, command)) = decode_command(frame) else {
            self.bad_frames = self.bad_frames.wrapping_add(1);
            return 0;
        };
        match self.command(now_ms, command) {
            Some(code) => {
                self.ack_seq = self.ack_seq.wrapping_add(1);
                encode_ack(
                    self.ack_seq,
                    &Ack {
                        command_type,
                        command_seq: seq,
                        code,
                    },
                    reply,
                )
            }
            None => 0,
        }
    }

    /// The duties decided by the last tick (zeros after a stop).
    pub const fn duty_permille(&self) -> [u16; 4] {
        self.duty_permille
    }

    /// The state, for LEDs and logs.
    pub fn state(&self) -> State {
        self.supervisor.state()
    }

    /// The attitude estimate.
    pub const fn attitude(&self) -> Quat {
        self.estimator.attitude()
    }

    /// Frames dropped because they were damaged or unknown.
    pub const fn bad_frames(&self) -> u32 {
        self.bad_frames
    }

    /// Record how long the last tick took (shown in telemetry).
    pub fn set_loop_us(&mut self, us: u32) {
        self.loop_us = us.min(u32::from(u16::MAX)) as u16;
    }

    /// A telemetry snapshot.
    pub fn telemetry(&self) -> Telemetry {
        let o = &self.observed;
        let rpy = self.estimator.attitude().to_euler();
        let low = o.vbat_mv.is_some_and(|v| v < p::BATTERY_LOW_MV);
        let flags = u8::from(self.saturated)
            | (u8::from(self.supervisor.link_alive(o.now_ms)) << 1)
            | (u8::from(o.imu_ok) << 2)
            | (u8::from(low) << 3);
        Telemetry {
            ms: o.now_ms,
            state: self.supervisor.state(),
            reason: self.supervisor.reason(),
            flags,
            rpy_cdeg: rpy.map(|a| (a.to_degrees() * 100.0) as i16),
            gyro_ddps: self
                .gyro_rad_s
                .map(|g| (g.to_degrees() * 10.0).clamp(-32_000.0, 32_000.0) as i16),
            duty_permille: self.duty_permille,
            vbat_mv: o.vbat_mv.unwrap_or(0),
            throttle_cap_permille: self.supervisor.throttle_cap_permille(),
            loop_us: self.loop_us,
        }
    }
}
