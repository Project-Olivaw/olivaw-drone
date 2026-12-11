//! The LEDs say what the core is doing. Red means the motors may spin.
//!
//! | state        | red         | green        | blue        |
//! |--------------|-------------|--------------|-------------|
//! | calibrating  | off         | link alive   | fast blink  |
//! | disarmed     | off         | link alive   | slow blink  |
//! | armed        | on          | link alive   | off         |
//! | failsafe     | fast blink  | link alive   | off         |
//! | motor test   | on          | link alive   | fast blink  |

use drone_board::Leds;
use drone_core::State;
use embassy_time::{Duration, Ticker};

use crate::shared::{SharedCore, with_core};

/// Refresh the LEDs ten times a second.
#[embassy_executor::task]
pub async fn run(core: &'static SharedCore, mut leds: Leds) {
    let mut ticker = Ticker::every(Duration::from_millis(100));
    let mut phase = 0u32;
    loop {
        ticker.next().await;
        phase = phase.wrapping_add(1);
        let (state, link) = with_core(core, |c| (c.state(), c.telemetry().flags & 0x02 != 0));
        let fast = phase.is_multiple_of(2);
        let slow = phase.is_multiple_of(10);
        let (red, blue) = match state {
            State::Calibrating => (false, fast),
            State::Disarmed => (false, slow),
            State::Armed => (true, false),
            State::Failsafe => (fast, false),
            State::MotorTest => (true, fast),
        };
        leds.set(red, link, blue);
    }
}
