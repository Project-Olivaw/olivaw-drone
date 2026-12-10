//! MPU-6050 family IMU: the I2C driver and the conversion from raw counts to body-frame units.
//! The driver follows `lazaro-imu` (same chips); the conversion is pure and host-tested.
#![no_std]

pub mod driver;
pub mod regs;
pub mod units;

pub use driver::{Chip, Config, Error, Mpu6x, RawSample};
pub use units::{ImuSample, to_body};
