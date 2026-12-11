# 08 Troubleshooting

Nothing here comes from experience with this kit yet: these are the failures the design
anticipates. Add the real ones as they happen.

## Stock firmware (Stage 0)

| Symptom | Likely cause |
| --- | --- |
| No `ESP-DRONE_...` network | board is blank or runs something else: flash Espressif's firmware ([02](02-stock-firmware-first-flight.md)) |
| Flips over at take-off | a motor turns the wrong way, or an A propeller sits where a B belongs |
| Pushes itself onto the floor | all propellers upside down or swapped A for B |
| Spins about its vertical axis | one pair of propellers swapped, or one motor weak |
| Drifts steadily one way | it booted on a tilted surface; reboot it level, then use the app's trim |
| Shakes or buzzes | a bent propeller, a loose motor in its mount, the cage touching a propeller |
| Resets when the thrust rises | weak or cold battery, thin battery leads, a low-rate cell |

## Our firmware

| Symptom | Likely cause | Where |
| --- | --- | --- |
| `i2c: 0 device(s)` | SDA and SCL are on other pins on this clone, or swapped | [05](05-bring-up-props-off.md) A7 |
| `imu: not found (UnknownChip(0x..))` | a different IMU. 0x68, 0x70, 0x71, 0x73 are accepted; anything else needs a driver | `firmware/drone-imu` |
| Stays in `calibrating` | it is being moved, or sits on something that vibrates; the gyro must be still for 1.5 s | |
| `acks: ['ok', 'not_level']` | tilted more than 10 degrees, or the IMU is turned on the board | [05](05-bring-up-props-off.md) C |
| `acks: ['ok', 'no_setpoint']` | setpoints are not arriving: wrong Wi-Fi, firewall, wrong address | `uv run drone gcs monitor` |
| `battery_low` on USB alone | not expected: without a battery the voltage is reported as "not measured". A reading between 2.5 and 3.5 V on USB means the divider sees USB power on this clone | [05](05-bring-up-props-off.md) B5 |
| Arms, then the wrong side speeds up | motor pins permuted or a roll/pitch sign is wrong. **Stop.** Positive feedback | [05](05-bring-up-props-off.md) D, C |
| Disarms by itself, reason `link_loss` | Wi-Fi dropouts over 200 ms; move the laptop closer, change `[link] ap_channel` | |
| Disarms by itself, reason `imu_fault` | I2C errors with the motors running: electrical noise. Look at the log for `IMU read failed` | |
| Resets when armed | brown-out (battery, leads, switch too small) or the watchdog; the boot log after the reset tells which | |
| `control: worst period` far above 2000 us | Wi-Fi activity is starving the loop | open question, see below |
| Oscillates on the rig | model mismatch | [06](06-tuning.md) |

## Open questions that only hardware can answer

- Whether a 500 Hz loop on the same core as the Wi-Fi driver keeps its period. The firmware logs
  the worst period every 30 s. If it does not hold, the control task moves to the second core.
- Whether reading the IMU at 400 kHz I2C next to four PWM motor lines is clean.
- Whether the gyro's 98 Hz filter is enough against motor vibration on a PCB frame.
- The real loop delay. The design assumes 5 ms and has margin for more.
