# 02 Stock firmware: the first flight

Stage 0. The drone flies with Espressif's firmware and app, not ours. Nothing on this page has
been done yet with this kit; the facts about the stock firmware come from Espressif's
[documentation](https://docs.espressif.com/projects/espressif-esp-drone/en/latest/gettingstarted.html)
and source, read in December 2026.

## 1. Assemble

Follow the [assembly manual](manual/README.md). In short: snap the feet off the panel and fit
them, solder the four motors (two wire colours mark the two directions), press the propellers on
**last**, and fit the cage.

Motor and propeller map (also [`hardware/schematics/01-motor-layout.png`](../hardware/schematics/01-motor-layout.png)):

| Motor | Position | Turns (seen from above) | Propeller |
| --- | --- | --- | --- |
| M1 | front right | counter-clockwise | B |
| M2 | back right | clockwise | A |
| M3 | back left | counter-clockwise | B |
| M4 | front left | clockwise | A |

The antenna end of the board is the back. If a motor turns the wrong way, swap its two wires.
If a propeller is the wrong type, the drone pushes itself onto the table instead of lifting.

## 2. Is there firmware on it?

Connect USB with **no battery and no propellers**. Look for a Wi-Fi network called
`ESP-DRONE_` followed by twelve hex digits (password `12345678`). If it appears, the clone
shipped with the stock firmware (or something like it) and you can skip to step 4.

## 3. If it is blank: build Espressif's firmware

Their repository builds with ESP-IDF (release 5.5 at the time of writing). This is their code
under their licence (GPL-3.0); clone it next to this repository, do not copy it in.

```sh
git clone https://github.com/espressif/esp-drone
cd esp-drone
idf.py set-target esp32s3
idf.py menuconfig          # check the board profile; the S3 build uses the ESP32_S2_DRONE_V1_2 pins
idf.py -p <port> flash monitor
```

Read their [set-up page](https://docs.espressif.com/projects/espressif-esp-drone/en/latest/getespidf.html)
for the ESP-IDF install. If the clone's seller provides their own firmware file, prefer that for
the first flight: it matches their board.

## 4. Before the battery goes in

- Propellers off. Battery polarity checked with a multimeter against the board's + mark.
- Battery in. A power LED lights. After a few seconds a blue LED blinks: sensors calibrated.
  The drone must sit **level and still** while it boots.
- If their firmware was built with the motor start-up test, each motor twitches in order. It is
  off by default.

## 5. Connect the app

Install "ESP-Drone" for
[Android](https://github.com/EspressifApps/ESP-Drone-Android) or
[iOS](https://github.com/EspressifApps/ESP-Drone-iOS). Join the drone's Wi-Fi, open the app,
press Connect: a green LED blinks while packets arrive. A PC alternative is a fork of Bitcraze's
cfclient ([leeebo/crazyflie-clients-python](https://github.com/leeebo/crazyflie-clients-python)),
which also plots the sensors.

With the propellers still off, raise the thrust a little: all four motors spin. Tilt the drone
by hand: the low side speeds up. That is the whole pre-flight test of the control direction.

## 6. Fly

- Cage on, propellers on (A and B in the right places), a room with a soft floor and nothing
  fragile, nobody within two metres, safety glasses on. Long hair tied back.
- Stand behind the drone, antenna towards you, so left is left.
- App defaults: maximum angle 15 degrees, thrust limited. Leave them.
- Raise the thrust slowly until it is light on its feet, then a little more. Expect it to drift:
  there is no position sensor. Small corrections, and land by lowering the thrust, not cutting it.
- First flights are ten-second hops. Stop when the red LED shows low battery.

## What to write down

Flight time on a full battery, the thrust setting at which it hovers, whether it drifts in one
direction (trim), the mass ready to fly. These go straight into `params.toml`: hover thrust and
mass together give the first real check of the thrust guess.

## How to stop it

Thrust to zero in the app. If the app is frozen: the stock firmware cuts the motors when
commands stop arriving, so walk out of Wi-Fi range or turn the phone's Wi-Fi off. If it is on
the ground and misbehaving: a towel over it, then pull the battery plug. Never reach into
spinning propellers, cage or not.
