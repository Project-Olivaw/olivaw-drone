//! Battery voltage through the on-board divider on the ADC pin.

use esp_hal::Blocking;
use esp_hal::analog::adc::{Adc, AdcCalCurve, AdcConfig, AdcPin, Attenuation};
use esp_hal::peripherals::{ADC1, GPIO2};

type Pin = AdcPin<GPIO2<'static>, ADC1<'static>, AdcCalCurve<ADC1<'static>>>;

/// The battery sense input.
pub struct Battery {
    adc: Adc<'static, ADC1<'static>, Blocking>,
    pin: Pin,
}

impl Battery {
    /// Configure ADC1 on the sense pin with the chip's factory calibration (readings in millivolt).
    pub fn new(adc1: ADC1<'static>, pin: GPIO2<'static>) -> Self {
        let mut config = AdcConfig::new();
        let pin = config.enable_pin_with_cal::<_, AdcCalCurve<ADC1<'static>>>(pin, Attenuation::_11dB);
        Self {
            adc: Adc::new(adc1, config),
            pin,
        }
    }

    /// One conversion: the battery voltage in millivolt (pin voltage times the divider ratio).
    pub fn read_mv(&mut self) -> u16 {
        let pin_mv = u32::from(self.adc.read_blocking(&mut self.pin));
        (pin_mv * drone_params::BATTERY_DIVIDER_PERMILLE / 1000).min(u32::from(u16::MAX)) as u16
    }
}
