//! Raw counts in the chip frame to g and rad/s in the body frame.

use crate::driver::RawSample;

/// One reading in the body frame (x forward, y left, z up).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ImuSample {
    /// Specific force, g. Level and at rest this is (0, 0, +1).
    pub accel_g: [f32; 3],
    /// Angular rate, rad/s.
    pub gyro_rad_s: [f32; 3],
}

fn rotate(m: &[[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// Scale by the configured ranges and turn chip axes into body axes (`drone_params::IMU_MOUNT`).
pub fn to_body(raw: &RawSample) -> ImuSample {
    let a = raw.accel.map(|c| f32::from(c) * drone_params::ACCEL_G_PER_LSB);
    let g = raw.gyro.map(|c| f32::from(c) * drone_params::GYRO_RAD_S_PER_LSB);
    ImuSample {
        accel_g: rotate(&drone_params::IMU_MOUNT, a),
        gyro_rad_s: rotate(&drone_params::IMU_MOUNT, g),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_g_and_full_scale() {
        // +/- 8 g is 4096 counts per g; +/- 2000 deg/s is 16.4 counts per deg/s (MPU-6050 datasheet)
        let s = to_body(&RawSample {
            accel: [0, 0, 4096],
            gyro: [164, 0, -1640],
            temp: 0,
        });
        assert!((s.accel_g[2] - 1.0).abs() < 1e-6);
        assert!((s.gyro_rad_s[0] - 10.0_f32.to_radians()).abs() < 1e-5);
        assert!((s.gyro_rad_s[2] + 100.0_f32.to_radians()).abs() < 1e-4);
    }
}
