//! Flight control with no hardware in it: everything here runs on the host, in the SITL and on
//! the ESP32-S3 unchanged.
//!
//! Frame: body x forward, y left, z up. Roll is about +x (left side up is positive), pitch about
//! +y (nose down is positive), yaw about +z (counter-clockwise seen from above is positive).
//! Units are in the names: `_rad`, `_rad_s`, `_n` (newton), `_nm`, `_g` (standard gravity).
//!
//! | Module | What | Derivation |
//! |---|---|---|
//! | [`mahony`] | attitude from gyro and accelerometer | `docs/derivations/03-attitude-estimator.md` |
//! | [`pid`] | PID with derivative on measurement, filter and anti-windup | `docs/derivations/04-pid-design.md` |
//! | [`cascade`] | angle loop around three rate loops | `docs/derivations/04-pid-design.md` |
//! | [`mixer`] | torques and thrust to four motor thrusts, with saturation | `docs/derivations/02-mixer.md` |
//! | [`thrust`] | motor thrust to PWM duty | `docs/derivations/01-quadrotor-dynamics.md` |
#![no_std]

pub mod cascade;
pub mod mahony;
pub mod math;
pub mod mixer;
pub mod pid;
pub mod thrust;

pub use cascade::{Cascade, CascadeConfig, Setpoint};
pub use mahony::{Mahony, MahonyConfig};
pub use math::{Quat, V3};
pub use mixer::{Mixed, Mixer};
pub use pid::{Pid, PidConfig};
pub use thrust::ThrustCurve;
