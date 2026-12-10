//! One PID loop: derivative on the measurement through a first-order filter, output limit, and an
//! integrator that stops when the output (or the mixer behind it) is saturated.
//! `docs/derivations/04-pid-design.md`.

/// Gains and limits. Units follow the loop: for a rate loop the error is rad/s and the output rad/s^2.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PidConfig {
    /// Proportional gain.
    pub kp: f32,
    /// Integral gain (per second).
    pub ki: f32,
    /// Derivative gain (seconds).
    pub kd: f32,
    /// Corner of the first-order filter on the derivative, Hz.
    pub d_cutoff_hz: f32,
    /// The output is clamped to plus or minus this.
    pub out_limit: f32,
}

/// Loop state.
#[derive(Debug, Clone, Copy)]
pub struct Pid {
    cfg: PidConfig,
    integral: f32,
    d_filtered: f32,
    last_measurement: Option<f32>,
}

impl Pid {
    /// A loop at rest.
    pub const fn new(cfg: PidConfig) -> Self {
        Self {
            cfg,
            integral: 0.0,
            d_filtered: 0.0,
            last_measurement: None,
        }
    }

    /// One step. `downstream_saturated` is the mixer saying it could not deliver the last output.
    pub fn update(&mut self, setpoint: f32, measurement: f32, dt_s: f32, downstream_saturated: bool) -> f32 {
        let c = self.cfg;
        let error = setpoint - measurement;
        // derivative of the measurement, not of the error: a setpoint step does not kick the output
        let d_raw = self
            .last_measurement
            .map_or(0.0, |last| -(measurement - last) / dt_s);
        self.last_measurement = Some(measurement);
        let alpha = dt_s / (dt_s + 1.0 / (core::f32::consts::TAU * c.d_cutoff_hz));
        self.d_filtered += alpha * (d_raw - self.d_filtered);

        let unclamped = c.kp * error + self.integral + c.kd * self.d_filtered;
        let out = unclamped.clamp(-c.out_limit, c.out_limit);
        // anti-windup: integrate unless that would push further into a limit
        let pushing = error * unclamped > 0.0;
        let limited = unclamped != out || downstream_saturated;
        if !(limited && pushing) {
            self.integral = (self.integral + c.ki * error * dt_s).clamp(-c.out_limit, c.out_limit);
        }
        out
    }

    /// Back to rest (on disarm, and while the motors are stopped).
    pub fn reset(&mut self) {
        *self = Self::new(self.cfg);
    }

    /// The integrator, in output units.
    pub const fn integral(&self) -> f32 {
        self.integral
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 0.002;

    fn cfg() -> PidConfig {
        PidConfig {
            kp: 40.0,
            ki: 200.0,
            kd: 1.6,
            d_cutoff_hz: 40.0,
            out_limit: 250.0,
        }
    }

    #[test]
    fn proportional_and_integral_on_a_constant_error() {
        // derivations/04, worked number: kp 40, ki 200, error 0.5 rad/s held for 0.1 s:
        // P = 20, I = 200 * 0.5 * 0.1 = 10, so the output is 30 rad/s^2 (the integrator lags one step).
        let mut pid = Pid::new(cfg());
        let mut out = 0.0;
        for _ in 0..50 {
            out = pid.update(0.5, 0.0, DT, false);
        }
        assert!((out - 30.0).abs() < 0.3, "{out}");
        assert!((pid.integral() - 10.0).abs() < 1e-3);
    }

    #[test]
    fn a_setpoint_step_does_not_kick_the_derivative() {
        let mut pid = Pid::new(cfg());
        pid.update(0.0, 0.0, DT, false);
        let out = pid.update(1.0, 0.0, DT, false);
        assert!((out - 40.0).abs() < 1e-3, "{out}"); // P alone: no D, and the integrator lags one step
        assert!((pid.integral() - 200.0 * DT).abs() < 1e-6);
    }

    #[test]
    fn the_derivative_opposes_a_moving_measurement() {
        let mut pid = Pid::new(PidConfig {
            kp: 0.0,
            ki: 0.0,
            ..cfg()
        });
        let mut out = 0.0;
        for k in 0..200 {
            out = pid.update(0.0, 2.0 * k as f32 * DT, DT, false); // measurement rising at 2 units/s
        }
        assert!((out + 1.6 * 2.0).abs() < 0.05, "{out}"); // settles at -kd * slope
    }

    #[test]
    fn the_integrator_stops_at_the_output_limit() {
        let mut pid = Pid::new(cfg());
        for _ in 0..5000 {
            assert!(pid.update(100.0, 0.0, DT, false).abs() <= 250.0);
        }
        assert!(pid.integral() < 1.0, "wound up to {}", pid.integral()); // P alone saturates: no integration
        // and it comes straight back when the error reverses
        assert!(pid.update(-1.0, 0.0, DT, false) < 0.0);
    }

    #[test]
    fn the_integrator_stops_when_the_mixer_is_saturated() {
        let mut pid = Pid::new(cfg());
        for _ in 0..500 {
            pid.update(0.5, 0.0, DT, true);
        }
        assert_eq!(pid.integral(), 0.0);
        // wind it up with the mixer in range, then saturate: an error that pulls the output back
        // towards zero still integrates, one that pushes further does not
        for _ in 0..50 {
            pid.update(0.5, 0.0, DT, false);
        }
        let wound = pid.integral();
        pid.update(0.5, 0.0, DT, true);
        assert_eq!(pid.integral(), wound);
        pid.update(-0.1, 0.0, DT, true);
        assert!(pid.integral() < wound);
    }

    #[test]
    fn reset_clears_the_state() {
        let mut pid = Pid::new(cfg());
        pid.update(1.0, 0.3, DT, false);
        pid.reset();
        assert_eq!(pid.integral(), 0.0);
        assert!((pid.update(0.0, 0.0, DT, false)).abs() < 1e-6);
    }
}
