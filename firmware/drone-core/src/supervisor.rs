//! Arming and failsafe: who is allowed to spin the motors, and when they stop.
//!
//! ```text
//!            arm (throttle low, level, still, IMU, battery, link)
//!  Disarmed ------------------------------------------------------> Armed
//!     ^  ^                                                         |  |
//!     |  +---- stop / tilt past the limit / IMU lost --------------+  | link lost,
//!     |                                                               | battery critical
//!     +---- ramp finished / stop / tilt / IMU lost ---- Failsafe <----+
//!  Disarmed <---- time is up / stop ---- MotorTest (from Disarmed only)
//! ```

use drone_control::Setpoint;
use drone_params as p;
use drone_proto::{AckCode, Command, Reason, State};

use crate::config::BATTERY_CRITICAL_HOLD_MS;

/// What the supervisor needs to know about the world each tick.
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // four independent facts, not a state
pub struct Observed {
    /// Milliseconds since boot (wraps; all comparisons use wrapping differences).
    pub now_ms: u32,
    /// The IMU answered recently.
    pub imu_ok: bool,
    /// The gyro bias is known and the estimator has an attitude.
    pub calibrated: bool,
    /// Roll and pitch are inside the arming limit.
    pub level: bool,
    /// The gyro is quiet.
    pub still: bool,
    /// Cosine of the tilt from vertical.
    pub cos_tilt: f32,
    /// Battery, millivolt, if measured.
    pub vbat_mv: Option<u16>,
}

/// What the motors should do this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Drive {
    /// All four at zero.
    Off,
    /// Closed loop: follow the setpoint with this throttle.
    Fly {
        /// Collective thrust, thousandths of full.
        throttle_permille: u16,
        /// Attitude setpoint.
        setpoint: Setpoint,
    },
    /// Open loop: a fixed duty on some motors.
    Test {
        /// Bit 0 = M1 ... bit 3 = M4.
        mask: u8,
        /// Duty, thousandths.
        duty_permille: u16,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Sticks {
    throttle_permille: u16,
    setpoint: Setpoint,
    at_ms: u32,
}

/// The state machine.
#[derive(Debug, Clone, Copy)]
pub struct Supervisor {
    state: State,
    reason: Reason,
    sticks: Option<Sticks>,
    throttle_cap_permille: u16,
    failsafe_from: (u32, u16),
    test: (u8, u16, u32),
    battery_critical_since: Option<u32>,
    calibrated: bool,
}

impl Default for Supervisor {
    fn default() -> Self {
        Self::new()
    }
}

fn centi_deg(v: i16) -> f32 {
    (f32::from(v) / 100.0).to_radians()
}

impl Supervisor {
    /// Disarmed, as at power-on.
    pub const fn new() -> Self {
        Self {
            state: State::Disarmed,
            reason: Reason::Boot,
            sticks: None,
            throttle_cap_permille: 1000,
            failsafe_from: (0, 0),
            test: (0, 0, 0),
            battery_critical_since: None,
            calibrated: false,
        }
    }

    /// The state for telemetry (`Calibrating` while disarmed and not ready to arm yet).
    pub fn state(&self) -> State {
        if self.state == State::Disarmed && !self.calibrated {
            State::Calibrating
        } else {
            self.state
        }
    }

    /// Why the drone last left the armed state.
    pub const fn reason(&self) -> Reason {
        self.reason
    }

    /// The throttle cap in force.
    pub const fn throttle_cap_permille(&self) -> u16 {
        self.throttle_cap_permille
    }

    /// True while setpoints are arriving.
    pub fn link_alive(&self, now_ms: u32) -> bool {
        self.sticks
            .is_some_and(|s| now_ms.wrapping_sub(s.at_ms) <= p::LINK_TIMEOUT_MS)
    }

    fn disarm(&mut self, reason: Reason) {
        self.state = State::Disarmed;
        self.reason = reason;
    }

    fn battery_low(obs: &Observed) -> bool {
        obs.vbat_mv.is_some_and(|v| v < p::BATTERY_LOW_MV)
    }

    /// Apply a command. Setpoints are not acknowledged (`None`).
    pub fn command(&mut self, command: Command, obs: &Observed) -> Option<AckCode> {
        match command {
            Command::Setpoint {
                throttle_permille,
                roll_cdeg,
                pitch_cdeg,
                yaw_rate_ddps,
            } => {
                let a = p::MAX_ANGLE_RAD;
                let y = p::MAX_YAW_RATE_RAD_S;
                self.sticks = Some(Sticks {
                    throttle_permille: throttle_permille.min(1000),
                    setpoint: Setpoint {
                        roll_rad: centi_deg(roll_cdeg).clamp(-a, a),
                        pitch_rad: centi_deg(pitch_cdeg).clamp(-a, a),
                        yaw_rate_rad_s: (f32::from(yaw_rate_ddps) / 10.0).to_radians().clamp(-y, y),
                    },
                    at_ms: obs.now_ms,
                });
                None
            }
            Command::Stop => {
                if self.state != State::Disarmed {
                    self.disarm(Reason::Command);
                }
                Some(AckCode::Ok)
            }
            Command::Arm => Some(self.try_arm(obs)),
            Command::MotorTest {
                mask,
                duty_permille,
                duration_ms,
            } => {
                if !matches!(self.state, State::Disarmed | State::MotorTest) {
                    return Some(AckCode::Busy);
                }
                if mask == 0 || mask > 0x0F || duration_ms == 0 || duty_permille > p::MOTOR_TEST_MAX_PERMILLE
                {
                    return Some(AckCode::BadValue);
                }
                let until = obs
                    .now_ms
                    .wrapping_add(u32::from(duration_ms).min(p::MOTOR_TEST_MAX_MS));
                self.test = (mask, duty_permille, until);
                self.state = State::MotorTest;
                Some(AckCode::Ok)
            }
            Command::ThrottleCap { permille } => {
                if permille > 1000 {
                    return Some(AckCode::BadValue);
                }
                self.throttle_cap_permille = permille;
                Some(AckCode::Ok)
            }
            Command::Ping => Some(AckCode::Ok),
        }
    }

    fn try_arm(&mut self, obs: &Observed) -> AckCode {
        if self.state != State::Disarmed {
            return AckCode::Busy;
        }
        if !obs.imu_ok {
            return AckCode::ImuFault;
        }
        if !obs.calibrated {
            return AckCode::Calibrating;
        }
        if Self::battery_low(obs) {
            return AckCode::BatteryLow;
        }
        let Some(sticks) = self.sticks.filter(|_| self.link_alive(obs.now_ms)) else {
            return AckCode::NoSetpoint;
        };
        if sticks.throttle_permille > p::ARM_THROTTLE_PERMILLE {
            return AckCode::ThrottleHigh;
        }
        if !obs.level {
            return AckCode::NotLevel;
        }
        if !obs.still {
            return AckCode::Moving;
        }
        self.state = State::Armed;
        self.battery_critical_since = None;
        AckCode::Ok
    }

    /// One control tick: decide what the motors do.
    pub fn tick(&mut self, obs: &Observed) -> Drive {
        self.calibrated = obs.calibrated && obs.imu_ok;
        let now = obs.now_ms;
        let flying = matches!(self.state, State::Armed | State::Failsafe);
        if flying && !obs.imu_ok {
            self.disarm(Reason::ImuFault);
        } else if flying && obs.cos_tilt < p::TILT_LIMIT_COS {
            self.disarm(Reason::Tilt);
        }
        match self.state {
            State::Armed => {
                let critical = obs.vbat_mv.is_some_and(|v| v < p::BATTERY_CRITICAL_MV);
                self.battery_critical_since = if critical {
                    self.battery_critical_since.or(Some(now))
                } else {
                    None
                };
                let flat = self
                    .battery_critical_since
                    .is_some_and(|t| now.wrapping_sub(t) >= BATTERY_CRITICAL_HOLD_MS);
                let cap = self.throttle_cap_permille;
                match self.sticks.filter(|_| self.link_alive(now)) {
                    Some(s) if !flat => Drive::Fly {
                        throttle_permille: s.throttle_permille.min(cap),
                        setpoint: s.setpoint,
                    },
                    other => {
                        self.state = State::Failsafe;
                        self.reason = if other.is_some() {
                            Reason::Battery
                        } else {
                            Reason::LinkLoss
                        };
                        let last = self.sticks.map_or(0, |s| s.throttle_permille.min(cap));
                        self.failsafe_from = (now, last);
                        Drive::Fly {
                            throttle_permille: last,
                            setpoint: Setpoint::default(),
                        }
                    }
                }
            }
            State::Failsafe => {
                let (t0, from) = self.failsafe_from;
                let elapsed = now.wrapping_sub(t0);
                if elapsed >= p::FAILSAFE_RAMP_MS {
                    self.state = State::Disarmed; // the reason was set on the way in
                    return Drive::Off;
                }
                let left = p::FAILSAFE_RAMP_MS - elapsed;
                let throttle = (u32::from(from) * left / p::FAILSAFE_RAMP_MS) as u16;
                Drive::Fly {
                    throttle_permille: throttle,
                    setpoint: Setpoint::default(),
                }
            }
            State::MotorTest => {
                let (mask, duty, until) = self.test;
                // `until - now` wraps to a huge number once the time is up
                if until.wrapping_sub(now) > p::MOTOR_TEST_MAX_MS || until == now {
                    self.state = State::Disarmed;
                    return Drive::Off;
                }
                Drive::Test {
                    mask,
                    duty_permille: duty,
                }
            }
            State::Disarmed | State::Calibrating => Drive::Off,
        }
    }
}
