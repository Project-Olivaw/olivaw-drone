//! The cascade: an angle loop (P) sets the roll and pitch rates, three rate loops (PID) set the
//! angular accelerations, the inertia turns those into torques. Yaw is a rate loop only: without
//! a magnetometer there is no heading to hold. `docs/derivations/04-pid-design.md`.

use crate::math::{Quat, V3};
use crate::pid::{Pid, PidConfig};

/// Gains and limits of the whole cascade.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CascadeConfig {
    /// Angle loop gain, 1/s: rate setpoint per radian of roll or pitch error.
    pub angle_kp: f32,
    /// Rate setpoint limit out of the angle loop, rad/s.
    pub max_rate_rad_s: f32,
    /// Roll and pitch rate loops (same gains: the airframe is symmetric).
    pub rate: PidConfig,
    /// Yaw rate loop.
    pub yaw: PidConfig,
    /// Moments of inertia about x, y, z, kg m^2.
    pub inertia_kg_m2: V3,
}

/// What the pilot asks for.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Setpoint {
    /// Roll angle, rad.
    pub roll_rad: f32,
    /// Pitch angle, rad.
    pub pitch_rad: f32,
    /// Yaw rate, rad/s.
    pub yaw_rate_rad_s: f32,
}

/// The loops' state.
#[derive(Debug, Clone, Copy)]
pub struct Cascade {
    cfg: CascadeConfig,
    roll: Pid,
    pitch: Pid,
    yaw: Pid,
}

impl Cascade {
    /// Loops at rest.
    pub const fn new(cfg: CascadeConfig) -> Self {
        Self {
            cfg,
            roll: Pid::new(cfg.rate),
            pitch: Pid::new(cfg.rate),
            yaw: Pid::new(cfg.yaw),
        }
    }

    /// The body rates the angle loop asks for.
    pub fn rate_setpoint(&self, sp: Setpoint, attitude: Quat) -> V3 {
        let [roll, pitch, _] = attitude.to_euler();
        let lim = self.cfg.max_rate_rad_s;
        [
            (self.cfg.angle_kp * (sp.roll_rad - roll)).clamp(-lim, lim),
            (self.cfg.angle_kp * (sp.pitch_rad - pitch)).clamp(-lim, lim),
            sp.yaw_rate_rad_s,
        ]
    }

    /// One step: torque demand in newton metre about x, y, z.
    pub fn update(
        &mut self,
        sp: Setpoint,
        attitude: Quat,
        gyro_rad_s: V3,
        dt_s: f32,
        mixer_saturated: bool,
    ) -> V3 {
        let want = self.rate_setpoint(sp, attitude);
        let accel = [
            self.roll.update(want[0], gyro_rad_s[0], dt_s, mixer_saturated),
            self.pitch.update(want[1], gyro_rad_s[1], dt_s, mixer_saturated),
            self.yaw.update(want[2], gyro_rad_s[2], dt_s, mixer_saturated),
        ];
        let i = self.cfg.inertia_kg_m2;
        [accel[0] * i[0], accel[1] * i[1], accel[2] * i[2]]
    }

    /// Clear the integrators and filters (disarmed, or motors stopped at zero throttle).
    pub fn reset(&mut self) {
        self.roll.reset();
        self.pitch.reset();
        self.yaw.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> CascadeConfig {
        let rate = PidConfig {
            kp: 40.0,
            ki: 0.0,
            kd: 0.0,
            d_cutoff_hz: 40.0,
            out_limit: 250.0,
        };
        CascadeConfig {
            angle_kp: 10.0,
            max_rate_rad_s: 7.0,
            rate,
            yaw: rate,
            inertia_kg_m2: [7e-5, 7e-5, 1.4e-4],
        }
    }

    #[test]
    fn worked_number_from_the_derivation() {
        // derivations/04: level and still, roll setpoint 0.1 rad: rate setpoint 1 rad/s,
        // acceleration 40 rad/s^2, torque 40 * 7e-5 = 2.8e-3 N m about x.
        let mut c = Cascade::new(cfg());
        let sp = Setpoint {
            roll_rad: 0.1,
            ..Setpoint::default()
        };
        assert_eq!(c.rate_setpoint(sp, Quat::IDENTITY), [1.0, 0.0, 0.0]);
        let t = c.update(sp, Quat::IDENTITY, [0.0; 3], 0.002, false);
        assert!((t[0] - 2.8e-3).abs() < 1e-7 && t[1].abs() < 1e-9 && t[2].abs() < 1e-9);
    }

    #[test]
    fn a_tilt_is_opposed_on_the_right_axis() {
        let mut c = Cascade::new(cfg());
        let nose_down = Quat::from_euler(0.0, 0.2, 0.0);
        let t = c.update(Setpoint::default(), nose_down, [0.0; 3], 0.002, false);
        assert!(t[1] < 0.0 && t[0].abs() < 1e-7); // negative pitch torque brings the nose up
    }

    #[test]
    fn the_rate_setpoint_is_limited() {
        let c = Cascade::new(cfg());
        let sp = Setpoint {
            roll_rad: 1.5,
            ..Setpoint::default()
        };
        assert_eq!(c.rate_setpoint(sp, Quat::IDENTITY)[0], 7.0);
    }
}
