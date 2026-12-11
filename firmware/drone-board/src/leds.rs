//! The three status LEDs.

use esp_hal::gpio::{AnyPin, Level, Output, OutputConfig};

const fn level(on: bool) -> Level {
    if on == drone_params::LEDS_ACTIVE_HIGH {
        Level::High
    } else {
        Level::Low
    }
}

/// Red, green, blue.
pub struct Leds {
    red: Output<'static>,
    green: Output<'static>,
    blue: Output<'static>,
}

impl Leds {
    /// Configure the pins as outputs, all off.
    pub fn new(red: AnyPin<'static>, green: AnyPin<'static>, blue: AnyPin<'static>) -> Self {
        let off = level(false);
        Self {
            red: Output::new(red, off, OutputConfig::default()),
            green: Output::new(green, off, OutputConfig::default()),
            blue: Output::new(blue, off, OutputConfig::default()),
        }
    }

    /// Set all three.
    pub fn set(&mut self, red: bool, green: bool, blue: bool) {
        self.red.set_level(level(red));
        self.green.set_level(level(green));
        self.blue.set_level(level(blue));
    }
}
