//! Mahony's complementary filter on the rotation group: the gyro is integrated, and the
//! accelerometer pulls the estimate of "up" back slowly. `docs/derivations/03-attitude-estimator.md`.

use crate::math::{Quat, V3, add, cross, norm, scale};

/// Filter gains.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MahonyConfig {
    /// Proportional gain, 1/s: the accelerometer corrects a tilt error with time constant `1 / kp`.
    pub kp: f32,
    /// Integral gain, 1/s^2: learns the gyro bias.
    pub ki: f32,
    /// The accelerometer is used only while `| |a| - 1 g |` is under this (g).
    pub accel_trust_band_g: f32,
}

/// The estimator state.
#[derive(Debug, Clone, Copy)]
pub struct Mahony {
    cfg: MahonyConfig,
    q: Quat,
    bias_rad_s: V3,
    seeded: bool,
}

impl Mahony {
    /// A level estimate that will be replaced by the first usable accelerometer reading.
    pub const fn new(cfg: MahonyConfig) -> Self {
        Self {
            cfg,
            q: Quat::IDENTITY,
            bias_rad_s: [0.0; 3],
            seeded: false,
        }
    }

    /// One step: `gyro_rad_s` and `accel_g` in the body frame, `dt_s` since the last step.
    pub fn update(&mut self, gyro_rad_s: V3, accel_g: V3, dt_s: f32) {
        let a = norm(accel_g);
        let trusted = (a - 1.0).abs() < self.cfg.accel_trust_band_g;
        if !self.seeded {
            if let Some(q) = Quat::from_accel(accel_g).filter(|_| trusted) {
                self.q = q;
                self.seeded = true;
            }
            return;
        }
        let mut rate = gyro_rad_s;
        if trusted {
            // error = measured up x estimated up: the rotation that brings the estimate onto the measurement
            let e = cross(scale(accel_g, 1.0 / a), self.q.up_in_body());
            self.bias_rad_s = add(self.bias_rad_s, scale(e, self.cfg.ki * dt_s));
            rate = add(rate, scale(e, self.cfg.kp));
        }
        self.q = self.q.integrate(add(rate, self.bias_rad_s), dt_s);
    }

    /// The attitude estimate.
    pub const fn attitude(&self) -> Quat {
        self.q
    }

    /// True once an accelerometer reading has set the first attitude.
    pub const fn is_seeded(&self) -> bool {
        self.seeded
    }

    /// The learnt gyro bias correction (added to the gyro).
    pub const fn bias_rad_s(&self) -> V3 {
        self.bias_rad_s
    }

    /// Forget everything (used when the IMU comes back after a fault).
    pub fn reset(&mut self) {
        *self = Self::new(self.cfg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CFG: MahonyConfig = MahonyConfig {
        kp: 1.0,
        ki: 0.05,
        accel_trust_band_g: 0.25,
    };
    const DT: f32 = 0.002;
    const DEG: f32 = core::f32::consts::PI / 180.0;

    #[test]
    fn first_reading_seeds_the_attitude() {
        let mut m = Mahony::new(CFG);
        let up = Quat::from_euler(15.0 * DEG, 5.0 * DEG, 0.0).up_in_body();
        m.update([0.0; 3], up, DT);
        let [r, p, _] = m.attitude().to_euler();
        assert!(m.is_seeded() && (r - 15.0 * DEG).abs() < 1e-4 && (p - 5.0 * DEG).abs() < 1e-4);
    }

    #[test]
    fn tilt_error_decays_with_time_constant_one_over_kp() {
        // derivations/03, worked number: kp = 1, ki = 0, an error of 10 degrees is 3.68 degrees after 1 s.
        let mut m = Mahony::new(MahonyConfig { ki: 0.0, ..CFG });
        m.update([0.0; 3], [0.0, 0.0, 1.0], DT); // seeded level
        let up = Quat::from_euler(10.0 * DEG, 0.0, 0.0).up_in_body(); // the truth is 10 degrees of roll
        for _ in 0..500 {
            m.update([0.0; 3], up, DT);
        }
        let err_deg = 10.0 - m.attitude().to_euler()[0] / DEG;
        assert!((err_deg - 3.68).abs() < 0.08, "error after 1 s: {err_deg}");
    }

    #[test]
    fn gyro_alone_is_followed_when_the_accelerometer_is_not_trusted() {
        let mut m = Mahony::new(CFG);
        m.update([0.0; 3], [0.0, 0.0, 1.0], DT);
        for _ in 0..250 {
            m.update([0.5, 0.0, 0.0], [0.0, 0.0, 1.6], DT); // 1.6 g: a punch of thrust
        }
        assert!((m.attitude().to_euler()[0] - 0.25).abs() < 1e-3);
    }

    #[test]
    fn a_constant_gyro_bias_is_learnt() {
        let mut m = Mahony::new(MahonyConfig {
            kp: 2.0,
            ki: 1.0,
            accel_trust_band_g: 0.25,
        });
        m.update([0.0; 3], [0.0, 0.0, 1.0], DT);
        for _ in 0..20_000 {
            m.update([0.03, 0.0, 0.0], [0.0, 0.0, 1.0], DT); // level and still, gyro reads 0.03 rad/s
        }
        assert!(m.attitude().to_euler()[0].abs() < 0.5 * DEG);
        assert!((m.bias_rad_s()[0] + 0.03).abs() < 0.003);
    }
}
