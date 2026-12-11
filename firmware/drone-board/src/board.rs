//! `Board::init`: peripherals in, typed parts out.

use esp_hal::peripherals::{FROM_CPU_INTR0, Peripherals, TIMG0, WIFI};

use crate::battery::Battery;
use crate::i2c::I2cBus;
use crate::leds::Leds;
use crate::motors::MotorPins;
use crate::watchdog::Watchdog;

/// Human-readable board name.
pub const BOARD_NAME: &str = "ESP-Drone clone (ESP32-S3)";

// The wiring below must match hardware/params.toml (the simulator, the diagram and the docs read
// that file). Change both together, and only after measuring the board.
const _: () = assert!(drone_params::MOTOR_GPIO[0] == 5);
const _: () = assert!(drone_params::MOTOR_GPIO[1] == 6);
const _: () = assert!(drone_params::MOTOR_GPIO[2] == 3);
const _: () = assert!(drone_params::MOTOR_GPIO[3] == 4);
const _: () = assert!(drone_params::I2C_SDA_GPIO == 11);
const _: () = assert!(drone_params::I2C_SCL_GPIO == 10);
const _: () = assert!(drone_params::LED_GPIO[0] == 8);
const _: () = assert!(drone_params::LED_GPIO[1] == 9);
const _: () = assert!(drone_params::LED_GPIO[2] == 7);
const _: () = assert!(drone_params::VBAT_ADC_GPIO == 2);

/// Board bring-up failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BoardError {
    /// LEDC timer or channel configuration was rejected.
    Pwm,
    /// I2C configuration was rejected.
    I2c,
}

impl core::fmt::Display for BoardError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Pwm => f.write_str("LEDC motor PWM configuration rejected"),
            Self::I2c => f.write_str("I2C bus configuration rejected"),
        }
    }
}

/// Radio and scheduler peripherals handed back to the binary untouched.
pub struct Radio {
    /// Wi-Fi peripheral.
    pub wifi: WIFI<'static>,
    /// Timer group 0 (esp-rtos time base).
    pub timg0: TIMG0<'static>,
    /// Software interrupt 0 (esp-rtos context switches).
    pub sw_int0: FROM_CPU_INTR0<'static>,
}

/// Everything the firmware tasks need.
pub struct Board {
    /// The four motor outputs, not yet driven (see [`crate::motors::Motors::new`]).
    pub motors: MotorPins,
    /// The shared I2C bus (IMU).
    pub i2c: &'static I2cBus,
    /// Red, green and blue LEDs.
    pub leds: Leds,
    /// Battery voltage.
    pub battery: Battery,
    /// Resets the chip if the control loop stops.
    pub watchdog: Watchdog,
    /// Radio and scheduler peripherals.
    pub radio: Radio,
}

impl Board {
    /// Split the peripherals along the drone's wiring. No motor pin is driven here: the gates
    /// stay low through the board's pull-down resistors until the control task configures LEDC
    /// at zero duty.
    ///
    /// # Errors
    ///
    /// [`BoardError::I2c`] if the I2C bus rejects its configuration.
    pub fn init(p: Peripherals) -> Result<Self, BoardError> {
        let i2c = crate::i2c::init(p.I2C0, p.GPIO11.into(), p.GPIO10.into())?;
        Ok(Self {
            motors: MotorPins {
                ledc: p.LEDC,
                pins: [p.GPIO5.into(), p.GPIO6.into(), p.GPIO3.into(), p.GPIO4.into()],
            },
            i2c,
            leds: Leds::new(p.GPIO8.into(), p.GPIO9.into(), p.GPIO7.into()),
            battery: Battery::new(p.ADC1, p.GPIO2),
            watchdog: Watchdog::new(p.RTC_TIMER),
            radio: Radio {
                wifi: p.WIFI,
                timg0: p.TIMG0,
                sw_int0: p.FROM_CPU_INTR0,
            },
        })
    }
}
