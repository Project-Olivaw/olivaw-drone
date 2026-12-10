//! Three-vectors and unit quaternions, just what the estimator needs.

use libm::{asinf, atan2f, cosf, sinf, sqrtf};

/// A vector in the body frame (or the world frame where a name says so).
pub type V3 = [f32; 3];

/// `a x b`.
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Euclidean length.
pub fn norm(a: V3) -> f32 {
    sqrtf(a[0] * a[0] + a[1] * a[1] + a[2] * a[2])
}

/// `a * k`.
pub fn scale(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// `a + b`.
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// Rotation from the body frame to the world frame, as a unit quaternion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat {
    /// Scalar part.
    pub w: f32,
    /// Vector part, x.
    pub x: f32,
    /// Vector part, y.
    pub y: f32,
    /// Vector part, z.
    pub z: f32,
}

impl Quat {
    /// No rotation: body axes on world axes.
    pub const IDENTITY: Self = Self {
        w: 1.0,
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    /// From roll, pitch and yaw (ZYX order: yaw, then pitch, then roll).
    pub fn from_euler(roll_rad: f32, pitch_rad: f32, yaw_rad: f32) -> Self {
        let (sr, cr) = (sinf(roll_rad / 2.0), cosf(roll_rad / 2.0));
        let (sp, cp) = (sinf(pitch_rad / 2.0), cosf(pitch_rad / 2.0));
        let (sy, cy) = (sinf(yaw_rad / 2.0), cosf(yaw_rad / 2.0));
        Self {
            w: cr * cp * cy + sr * sp * sy,
            x: sr * cp * cy - cr * sp * sy,
            y: cr * sp * cy + sr * cp * sy,
            z: cr * cp * sy - sr * sp * cy,
        }
    }

    /// The attitude with zero yaw whose "up" matches an accelerometer reading taken at rest.
    /// Returns `None` if the reading is too short to have a direction.
    pub fn from_accel(accel_g: V3) -> Option<Self> {
        let n = norm(accel_g);
        if n < 0.1 {
            return None;
        }
        let [ax, ay, az] = scale(accel_g, 1.0 / n);
        let roll = atan2f(ay, az);
        let pitch = atan2f(-ax, sqrtf(ay * ay + az * az));
        Some(Self::from_euler(roll, pitch, 0.0))
    }

    /// World "up" written in body axes: the direction an accelerometer at rest points to.
    pub fn up_in_body(self) -> V3 {
        let Self { w, x, y, z } = self;
        [
            2.0 * (x * z - w * y),
            2.0 * (y * z + w * x),
            1.0 - 2.0 * (x * x + y * y),
        ]
    }

    /// Roll, pitch, yaw in radians (ZYX).
    pub fn to_euler(self) -> V3 {
        let Self { w, x, y, z } = self;
        let roll = atan2f(2.0 * (w * x + y * z), 1.0 - 2.0 * (x * x + y * y));
        let pitch = asinf((2.0 * (w * y - z * x)).clamp(-1.0, 1.0));
        let yaw = atan2f(2.0 * (w * z + x * y), 1.0 - 2.0 * (y * y + z * z));
        [roll, pitch, yaw]
    }

    /// Cosine of the angle between body z and world z: 1 level, 0 on its side, -1 upside down.
    pub fn cos_tilt(self) -> f32 {
        1.0 - 2.0 * (self.x * self.x + self.y * self.y)
    }

    /// Advance by a body-frame rotation `rate_rad_s` over `dt_s` (first order), then renormalise.
    #[must_use]
    pub fn integrate(self, rate_rad_s: V3, dt_s: f32) -> Self {
        let Self { w, x, y, z } = self;
        let [gx, gy, gz] = scale(rate_rad_s, 0.5 * dt_s);
        let q = Self {
            w: w - x * gx - y * gy - z * gz,
            x: x + w * gx + y * gz - z * gy,
            y: y + w * gy - x * gz + z * gx,
            z: z + w * gz + x * gy - y * gx,
        };
        let n = sqrtf(q.w * q.w + q.x * q.x + q.y * q.y + q.z * q.z);
        if n > 0.0 {
            Self {
                w: q.w / n,
                x: q.x / n,
                y: q.y / n,
                z: q.z / n,
            }
        } else {
            Self::IDENTITY
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEG: f32 = core::f32::consts::PI / 180.0;

    #[test]
    fn euler_round_trip() {
        let q = Quat::from_euler(20.0 * DEG, -10.0 * DEG, 35.0 * DEG);
        let [r, p, y] = q.to_euler();
        assert!(
            (r - 20.0 * DEG).abs() < 1e-5 && (p + 10.0 * DEG).abs() < 1e-5 && (y - 35.0 * DEG).abs() < 1e-5
        );
    }

    #[test]
    fn roll_left_side_up_puts_gravity_on_plus_y() {
        // derivations/03: rolled by +30 degrees the accelerometer reads (0, sin 30, cos 30) g
        let up = Quat::from_euler(30.0 * DEG, 0.0, 0.0).up_in_body();
        assert!(up[0].abs() < 1e-6 && (up[1] - 0.5).abs() < 1e-6 && (up[2] - 0.866_025_4).abs() < 1e-6);
    }

    #[test]
    fn nose_down_puts_gravity_on_minus_x() {
        let up = Quat::from_euler(0.0, 30.0 * DEG, 0.0).up_in_body();
        assert!((up[0] + 0.5).abs() < 1e-6 && up[1].abs() < 1e-6);
    }

    #[test]
    fn from_accel_recovers_roll_and_pitch() {
        let truth = Quat::from_euler(12.0 * DEG, -7.0 * DEG, 0.0);
        let q = Quat::from_accel(truth.up_in_body()).unwrap();
        let [r, p, _] = q.to_euler();
        assert!((r - 12.0 * DEG).abs() < 1e-5 && (p + 7.0 * DEG).abs() < 1e-5);
        assert!(Quat::from_accel([0.0, 0.0, 0.01]).is_none());
    }

    #[test]
    fn integrating_a_roll_rate_rolls() {
        let mut q = Quat::IDENTITY;
        for _ in 0..500 {
            q = q.integrate([1.0, 0.0, 0.0], 0.002); // 1 rad/s for 1 s
        }
        assert!((q.to_euler()[0] - 1.0).abs() < 1e-3);
        assert!((q.cos_tilt() - libm::cosf(1.0)).abs() < 1e-3);
    }
}
