//! The flight controller with no hardware in it. The board hands [`Core::tick`] an IMU sample and
//! a battery voltage every 2 ms and writes the four duties it returns; UDP frames go through
//! [`Core::handle_frame`]. The SITL (`drone-sitl`) drives exactly the same two calls.
//!
//! "Safe" for this robot means **all four motors at zero duty**. The safety contract is
//! `tests/safety.rs`: boots with the motors off, arming needs a low throttle and a level, still
//! drone, a stop always works, link loss levels and ramps down, a tilt past the limit or a lost
//! IMU cuts the motors. Never weaken those tests.
#![no_std]

pub mod calib;
pub mod config;
pub mod core;
pub mod supervisor;

pub use crate::core::{Core, Inputs};
pub use drone_imu::ImuSample;
pub use drone_proto::{AckCode, Command, Reason, State, Telemetry};
pub use supervisor::{Drive, Observed, Supervisor};
