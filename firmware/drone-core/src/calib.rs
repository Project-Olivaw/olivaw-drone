//! Gyro bias at boot: the mean over a window in which the drone did not move.

use drone_params::{ARM_STILL_RAD_S, GYRO_CALIBRATION_MS, LOOP_HZ};

const WINDOW: u32 = GYRO_CALIBRATION_MS * LOOP_HZ / 1000;

/// Collects gyro samples until a whole window is still.
#[derive(Debug, Clone, Copy)]
pub struct GyroCalibrator {
    sum: [f32; 3],
    lo: [f32; 3],
    hi: [f32; 3],
    count: u32,
    bias: Option<[f32; 3]>,
}

impl Default for GyroCalibrator {
    fn default() -> Self {
        Self::new()
    }
}

impl GyroCalibrator {
    /// Nothing collected.
    pub const fn new() -> Self {
        Self {
            sum: [0.0; 3],
            lo: [f32::MAX; 3],
            hi: [f32::MIN; 3],
            count: 0,
            bias: None,
        }
    }

    /// Add a sample (rad/s). The window restarts if the drone moved.
    pub fn add(&mut self, gyro_rad_s: [f32; 3]) {
        if self.bias.is_some() {
            return;
        }
        for i in 0..3 {
            self.sum[i] += gyro_rad_s[i];
            self.lo[i] = self.lo[i].min(gyro_rad_s[i]);
            self.hi[i] = self.hi[i].max(gyro_rad_s[i]);
        }
        self.count += 1;
        if (0..3).any(|i| self.hi[i] - self.lo[i] > ARM_STILL_RAD_S) {
            *self = Self::new();
        } else if self.count >= WINDOW {
            self.bias = Some(self.sum.map(|s| s / self.count as f32));
        }
    }

    /// The bias, once a still window was seen.
    pub const fn bias(&self) -> Option<[f32; 3]> {
        self.bias
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_still_window_gives_the_mean() {
        let mut c = GyroCalibrator::new();
        for k in 0..WINDOW {
            assert!(c.bias().is_none());
            c.add([0.02 + 0.001 * (k % 2) as f32, -0.01, 0.0]);
        }
        let b = c.bias().unwrap();
        assert!((b[0] - 0.0205).abs() < 1e-4 && (b[1] + 0.01).abs() < 1e-6);
    }

    #[test]
    fn motion_restarts_the_window() {
        let mut c = GyroCalibrator::new();
        for _ in 0..WINDOW - 1 {
            c.add([0.0; 3]);
        }
        c.add([1.0, 0.0, 0.0]); // picked up
        assert!(c.bias().is_none());
        for _ in 0..WINDOW {
            c.add([0.0; 3]);
        }
        assert_eq!(c.bias(), Some([0.0; 3]));
    }
}
