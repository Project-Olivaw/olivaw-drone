//! The generated constants (`drone_params`) put into the control crate's types.

use drone_control::{CascadeConfig, MahonyConfig, Mixer, PidConfig, ThrustCurve};
use drone_params as p;

/// The mixer for this airframe.
pub const MIXER: Mixer = Mixer {
    roll_n_per_nm: p::MIX_ROLL_N_PER_NM,
    pitch_n_per_nm: p::MIX_PITCH_N_PER_NM,
    yaw_n_per_nm: p::MIX_YAW_N_PER_NM,
    max_thrust_n: p::MOTOR_MAX_THRUST_N,
};

/// The thrust curve of one motor.
pub const THRUST: ThrustCurve = ThrustCurve {
    max_thrust_n: p::MOTOR_MAX_THRUST_N,
    linear_fraction: p::THRUST_LINEAR_FRACTION,
};

/// The designed loops.
pub const CASCADE: CascadeConfig = CascadeConfig {
    angle_kp: p::ANGLE_KP,
    max_rate_rad_s: p::MAX_RATE_RAD_S,
    rate: PidConfig {
        kp: p::RATE_KP,
        ki: p::RATE_KI,
        kd: p::RATE_KD,
        d_cutoff_hz: p::D_CUTOFF_HZ,
        out_limit: p::MAX_ANGULAR_ACCEL_RAD_S2,
    },
    yaw: PidConfig {
        kp: p::YAW_KP,
        ki: p::YAW_KI,
        kd: 0.0,
        d_cutoff_hz: p::D_CUTOFF_HZ,
        out_limit: p::MAX_YAW_ACCEL_RAD_S2,
    },
    inertia_kg_m2: p::INERTIA_KG_M2,
};

/// The estimator gains.
pub const MAHONY: MahonyConfig = MahonyConfig {
    kp: p::MAHONY_KP,
    ki: p::MAHONY_KI,
    accel_trust_band_g: p::ACCEL_TRUST_BAND_G,
};

/// A critical battery must last this long before it triggers the failsafe (a punch sags the pack).
pub const BATTERY_CRITICAL_HOLD_MS: u32 = 1000;
