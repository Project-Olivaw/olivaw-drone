//! Board support for the ESP-Drone clone: an ESP32-S3 module on a PCB that is also the frame.
//! The only crate that knows the wiring. The pin numbers are Espressif's `ESP32_S2_DRONE_V1_2`
//! profile, which their ESP32-S3 build also uses; a clone may differ, so every pin is `[measure]`
//! until `docs/05-bring-up-props-off.md` has been walked on the real board.
#![no_std]

pub mod battery;
pub mod board;
pub mod i2c;
pub mod leds;
pub mod motors;
pub mod watchdog;

pub use battery::Battery;
pub use board::{BOARD_NAME, Board, BoardError, Radio};
pub use leds::Leds;
pub use motors::{MotorPins, Motors};
pub use watchdog::Watchdog;
