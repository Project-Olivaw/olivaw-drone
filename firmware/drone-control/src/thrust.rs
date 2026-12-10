//! Motor thrust to PWM duty. A brushed motor and a fixed propeller give, to a good fit,
//! `thrust / max = a * d + (1 - a) * d^2` with `d` the duty from 0 to 1.
//! `docs/derivations/01-quadrotor-dynamics.md`, "Motor".

use libm::sqrtf;

/// The fitted curve of one motor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThrustCurve {
    /// Thrust at full duty, newton.
    pub max_thrust_n: f32,
    /// The linear part `a`, from 0 (pure square law) to 1 (linear).
    pub linear_fraction: f32,
}

impl ThrustCurve {
    /// Thrust for a duty from 0 to 1.
    pub fn thrust_n(self, duty: f32) -> f32 {
        let d = duty.clamp(0.0, 1.0);
        let a = self.linear_fraction;
        self.max_thrust_n * (a * d + (1.0 - a) * d * d)
    }

    /// Duty from 0 to 1 that gives `thrust_n` (clamped to what the motor can do).
    pub fn duty(self, thrust_n: f32) -> f32 {
        let u = (thrust_n / self.max_thrust_n).clamp(0.0, 1.0);
        let a = self.linear_fraction;
        let b = 1.0 - a;
        if b < 1e-3 {
            return u;
        }
        (-a + sqrtf(a * a + 4.0 * b * u)) / (2.0 * b)
    }

    /// Duty in thousandths, the unit the board takes.
    pub fn duty_permille(self, thrust_n: f32) -> u16 {
        (self.duty(thrust_n) * 1000.0 + 0.5) as u16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CURVE: ThrustCurve = ThrustCurve {
        max_thrust_n: 0.25,
        linear_fraction: 0.4,
    };

    #[test]
    fn worked_number_from_the_derivation() {
        // derivations/01: a = 0.4, u = 0.5 -> d = (-0.4 + sqrt(0.16 + 1.2)) / 1.2 = 0.6385
        assert!((CURVE.duty(0.125) - 0.6385).abs() < 1e-4);
        assert_eq!(CURVE.duty_permille(0.125), 638);
    }

    #[test]
    fn duty_inverts_thrust() {
        for k in 0..=20 {
            let d = k as f32 / 20.0;
            assert!((CURVE.duty(CURVE.thrust_n(d)) - d).abs() < 1e-5);
        }
    }

    #[test]
    fn clamps_at_both_ends() {
        assert_eq!(CURVE.duty_permille(-1.0), 0);
        assert_eq!(CURVE.duty_permille(9.0), 1000);
        let linear = ThrustCurve {
            max_thrust_n: 1.0,
            linear_fraction: 1.0,
        };
        assert!((linear.duty(0.3) - 0.3).abs() < 1e-6);
    }
}
