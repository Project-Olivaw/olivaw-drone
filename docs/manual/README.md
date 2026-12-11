# Olivaw Drone: assembly manual

**Juan Manuel Young Hoyos** · [@Youngermaster](https://github.com/Youngermaster) · Project Olivaw

[This robot](https://github.com/Project-Olivaw/olivaw-drone) · [ESP-Drone](https://github.com/espressif/esp-drone) · [Project Olivaw](https://github.com/Project-Olivaw)

PDF version: [olivaw-drone-assembly-manual.pdf](olivaw-drone-assembly-manual.pdf)

<p align="center"><img src="img/hero.png" width="640"></p>

An ESP-Drone clone kit (the circuit board is the frame, four brushed motors), a printed propeller cage and a one-axis tether rig for testing our own flight controller. 6 printed pieces, 2 bearings, 7 screws, 7 inserts. Drawn before the kit arrived: nothing here was built yet.

## How this manual works

> **Warning.** **Drawn before the kit arrived.** Nothing in this manual has been built. The drone is an ESP-Drone clone bought as a kit; its pictures here are simple blocks drawn from Espressif's published design, and the clone may differ. Every size taken from that design and not from the real parts is marked `[measure]` in [`hardware/params.toml`](../../hardware/params.toml). Measure, correct the file, rebuild the CAD, then print.

Four small builds. Do them in this order.

<p align="center"><img src="img/map.png" width="62%"></p>

|  | Build | What you make |
| --- | --- | --- |
| **A** | The drone kit | feet and motors on the board, the switch lead, the battery |
| **B** | Cage and propellers | the printed cage clipped on; propellers last, and only when a step says so |
| **C** | The tether rig | base, two uprights with bearings, the cradle that rolls between them |
| **D** | Drone on the rig | strapped down, level, free to roll 35 degrees each way and nothing else |

In every picture the **coloured** parts are the ones you add in that step. **Pale** parts are already there. A blue arrow shows the way a part goes on.

Screws are colour-coded by length in the pictures (real ones are all the same colour):

| Screw | Colour in the pictures |
| --- | --- |
| M3 x 8 | blue |
| M3 x 12 | green |
| M3 x 16 | yellow |

Yellow cylinders are heat-set inserts, light grey discs are washers.

> **Warning.** **Four rules, from the project roadmap.** Fly Espressif's stock firmware first. Our own firmware never flies free before it passes the tethered bench. Propellers off for every firmware test that is not a thrust test. Keep one way to cut power that does not depend on the firmware: the switch lead of step A3.

## Parts

Printed parts. The number is how many you need. Print settings and masses: [`hardware/cad/CAD_REPORT.md`](../../hardware/cad/CAD_REPORT.md).

| <img src="img/part-fit_test.png" width="150"> | <img src="img/part-guard.png" width="150"> | <img src="img/part-rig_base.png" width="150"> | <img src="img/part-rig_upright.png" width="150"> |
| :---: | :---: | :---: | :---: |
| **1 x** fit test | **1 x** propeller cage | **1 x** rig base | **2 x** rig upright |

| <img src="img/part-rig_cradle.png" width="150"> | <img src="img/part-rig_pad.png" width="150"> |
| :---: | :---: |
| **1 x** rig cradle | **1 x** TPU pad |


> Everything is PETG except the pad, which is TPU. The cage is thin on purpose: two perimeters, no supports.

Bought parts. The kit comes **without a battery**.

| <img src="img/part-kit.png" width="150"> | <img src="img/part-prop.png" width="150"> | <img src="img/part-battery.png" width="150"> | <img src="img/part-brg_623.png" width="150"> |
| :---: | :---: | :---: | :---: |
| **1 x** board, feet, motors | **4 x** propeller | **1 x** 1S battery | **2 x** 623ZZ |

| <img src="img/part-strap.png" width="150"> |
| :---: |
| **1 x** 10 mm strap |


| Hardware | Qty | Where |
| --- | --- | --- |
| M3 x 16 | 1 | ballast under the cradle |
| M3 x 12 | 2 | pivot axles, through the bearings into the cradle |
| M3 x 8 | 4 | uprights to the base |
| M3 heat-set insert | 7 | 4 in the uprights, 2 in the cradle ends, 1 under the cradle |
| 623ZZ bearing, 3 x 10 x 4 mm | 2 | one in each upright |
| 10 mm hook-and-loop strap | 1 | holds the drone on the cradle |
| JST PH 2.0 connector sets | 2 | the switch lead |
| Slide or rocker switch, 5 A DC or more | 1 | the switch lead |

To buy, because the kit does not bring them: a **1S (3.7 V) LiPo of 300 to 380 mAh** with a PH 2.0 plug, a 1S charger, the switch, the strap. The full list with notes: [`hardware/bom.md`](../../hardware/bom.md).

> **Warning.** **Never a 2S pack.** 7.4 V destroys the 3.7 V motors and the board.

Tools: 2 mm hex key, soldering iron (inserts, switch lead), multimeter, calipers, a scale that reads 0.01 g, heat-shrink tube, a LiPo-safe bag for charging.

## Fit test

One small print that tells you if your printer and the real parts agree with the drawing, before you print the cage and the rig. Nothing gets built onto it.

### T1  Bearing, insert, motor  (`fit_test`, PETG)

**You need:** 1 x fit test, 1 x 623ZZ, 1 x M3 insert, 1 x motor

<p align="center"><img src="img/fit-test.png" width="640"></p>

Push the 623ZZ into the round seat with your thumb. Set an insert into the small hole with the soldering iron. Snap one motor into the open clip: this is the same clip the cage has.

> **Good:** the bearing goes in with a firm push, stops flush and does not fall out; its inner ring still spins. The insert sits flush and straight. The motor snaps in, does not slide when you shake the piece, and comes out again without white marks in the plastic.

| If | Then | Change in `hardware/params.toml` |
| --- | --- | --- |
| the bearing drops in or falls out | seat too loose | `[bearing] press_fit_undersize_mm` from 0.05 to 0.10 |
| the bearing will not go in, or feels rough afterwards | seat too tight | `[bearing] press_fit_undersize_mm` from 0.05 to 0.00 |
| the motor slides in the clip | clip too loose | `[guard] clip_grip_mm` up by 0.1 |
| the clip cracks or the motor will not go in | clip too tight | `[guard] clip_grip_mm` down by 0.1 |
| the motor is not 7.0 mm across | the kit differs | `[motors] can_diameter_mm`: the measured value |

> After any change: `cd hardware/cad && ./cad.sh`, then print the fit test again.

## Heat-set inserts

Seven M3 inserts. Iron at about 230 degrees C for PETG, a tip that fits inside the insert, no force: let the heat do it, stop when the insert is flush, and press it flat against something cold while it sets.

### I1  Uprights  (2 times)

**You need:** 2 x rig upright, 4 x M3 insert

<p align="center"><img src="img/inserts-upright.png" width="640"></p>

Two inserts into the foot of each upright, from below. They take the screws that come up through the base.

### I2  Cradle

**You need:** 1 x rig cradle, 3 x M3 insert

<p align="center"><img src="img/inserts-cradle.png" width="640"></p>

One insert into each end of the cradle, on the pivot line: these are the axles' threads. One insert into the underside of the long bar, for the ballast screw. The picture looks at the cradle from below.

> **Good:** a screw runs into every insert by hand and stands square to the face.

## A. The drone kit

Espressif's assembly guide for the original design is the reference for the kit itself: [ESP-Drone, get started](https://docs.espressif.com/projects/espressif-esp-drone/en/latest/gettingstarted.html). The steps below are what that design needs. The repository's guide has the detail and the checks: [`docs/02-stock-firmware-first-flight.md`](../../docs/02-stock-firmware-first-flight.md).

### A1  Feet

**You need:** 1 x board, feet, motors

<p align="center"><img src="img/a1.png" width="640"></p>

On Espressif's design the feet are pieces of the same circuit board panel: snap them off, clean the edge, and fit one under the end of each arm. How the clone's feet are held (pressed, glued or soldered) is not known yet: follow the kit's own sheet.

### A2  Motors  (props stay off)

**You need:** 4 x motor

<p align="center"><img src="img/a2.png" width="640"></p>

Two motors turn clockwise and two counter-clockwise; the two kinds have different wire colours. Fit each one at the end of its arm, shaft up, and connect its two wires to that arm's motor pads. Which kind goes on which arm: follow the kit's own sheet, then **check it** in the bring-up tables, with the propellers off.

<p align="center"><img src="img/01-motor-layout.png" width="60%"></p>

> This numbering and these directions are Espressif's. On a clone they are `[measure]`: the bring-up page finds out which motor each output really drives before a propeller goes on.

### A3  The switch lead, then the battery

**You need:** 1 x 1S battery

<p align="center"><img src="img/a3.png" width="640"></p>

Make the lead of the drawing below from two PH 2.0 connector sets and the switch. Check with a multimeter that plus reaches plus. Only then: switch off, plug the lead into the board, the battery into the lead, and lay the battery on top of the board. It gets tied down in build D, or with a rubber band for free flight.

<p align="center"><img src="img/03-switch-lead.png" width="80%"></p>

> **Warning.** PH 2.0 leads are sold wired both ways round. A reversed battery destroys the board at once. Measure first.

## B. Cage and propellers

### B1  Cage  (from below)

**You need:** 1 x propeller cage

<p align="center"><img src="img/b1.png" width="640"></p>

Hold the drone above the cage. Each top hoop has a gap: turn the cage so the four gaps face the board, and the arms pass through them. Push up until the four clips snap onto the motor cans, below the board.

> **Good:** all four clips are home, the cage does not rock, and the board, not the cage, carries the motors. Weigh the cage and write the number into `[mass] guard_g`: it changes the hover throttle.

### B2  Propellers  (only for a thrust test or a flight)

**You need:** 4 x propeller

<p align="center"><img src="img/b2.png" width="640"></p>

Two kinds, marked A and B on the hub. A goes on the clockwise motors (back right, front left), B on the counter-clockwise ones (front right, back left). Push each one straight down onto its shaft.

> **Good:** spin each propeller by hand: it clears the top hoop all round. A propeller of the wrong kind blows air **up**. Hold a strip of paper under each one in the first thrust test.

> **Warning.** Propellers come **off** again for flashing, for the bring-up and for anything else that is not a thrust test or a flight. Eye protection when they are on.

## C. The tether rig

### C1  Bearings

**You need:** 2 x rig upright, 2 x 623ZZ

<p align="center"><img src="img/c1.png" width="640"></p>

Press one 623ZZ into the seat of each upright. The seat is on the face with the stop peg: the inner face.

### C2  First upright

**You need:** 1 x rig base, 1 x rig upright, 2 x M3 x 8 (blue)

<p align="center"><img src="img/c2.png" width="640"></p>

Stand one upright on the end of the base, peg towards the middle. Two M3 x 8 screws from below.

### C3  Pad and ballast

**You need:** 1 x rig cradle, 1 x TPU pad, 1 x M3 x 16 (yellow)

<p align="center"><img src="img/c3.png" width="640"></p>

Lay the TPU pad on the deck of the cradle, slots over slots. Run the M3 x 16 screw into the insert on the underside and leave about 12 mm of it hanging: it is the weight that makes the cradle hang level.

### C4  Cradle onto the first upright

**You need:** 1 x M3 x 12 (green)

<p align="center"><img src="img/c4.png" width="640"></p>

Bring the end of the cradle up to the upright so that the stop peg enters the curved slot. One M3 x 12 screw from outside, through the bearing, into the cradle's insert. Snug, not tight: the bearing's inner ring must turn.

### C5  Second upright

**You need:** 1 x rig upright, 1 x M3 x 12 (green), 2 x M3 x 8 (blue)

<p align="center"><img src="img/c5.png" width="640"></p>

The same on the other side: peg into the slot, axle screw through the bearing, then two M3 x 8 from below.

> **Good:** the cradle swings freely, stops at about 35 degrees each way against the pegs, and comes to rest level by itself. If it rests tilted, turn the ballast screw or add a nut to it.

## D. Drone on the rig

### D1  Drone onto the cradle  (props off)

<p align="center"><img src="img/d1.png" width="640"></p>

Set the drone on the pad, feet either side of the bar, its front towards one upright: the rig lets it **roll** and nothing else. Centre it by eye on the pivot line.

### D2  Strap

**You need:** 1 x 10 mm strap

<p align="center"><img src="img/d2.png" width="640"></p>

Thread the strap up through one slot of the deck, over the battery and down through the other. Pull it firm.

### D3  Check the travel  (by hand)

<p align="center"><img src="img/d3.png" width="640"></p>

Roll the drone to both stops by hand. Nothing touches the uprights or the base. Let go: it returns to level. Clamp or tape the base to the table.

> **Warning.** The rig holds one axis of a 60 g drone at part throttle. It is not a cage: stand to the side, keep your hand on the switch, and keep the throttle cap of the bench tool where the guide puts it.

## First run

In this order. Each line is a page of the guide in [`docs/`](../../docs/00-overview.md).

| Do | Expect |
| --- | --- |
| Charge the battery in the LiPo bag; weigh drone, battery, cage | numbers for `params.toml` |
| Stock firmware, propellers off: connect with the app | the app sees the drone, attitude follows your hand |
| Stock firmware, propellers on, outdoors or a clear room | a short hover: the kit works |
| Our firmware, propellers off: `./scripts/flash.sh`, then bring-up tables A to E | every row filled in, every motor on its own output |
| Our firmware on the rig, propellers on, throttle capped | it holds level, takes a 10 degree step, recovers from a tap |
| Switch off between every one of these | motors stop whatever the firmware is doing |

| If | Fix |
| --- | --- |
| a motor spins the wrong way | swap its two wires |
| the wrong motor answers a motor test | correct `[pins]` in `params.toml`, regenerate, flash |
| it flips at once on the rig | a propeller of the wrong kind, or a motor on the wrong output: props off, bring-up table again |
| it oscillates on the rig | switch off; measure the thrust and the motor lag ([`docs/06-tuning.md`](../../docs/06-tuning.md)), redesign the gains |
| the board resets when the motors start | battery too small or too old, or the switch lead too thin or too long |

## About this manual

The pictures are drawn from `hardware/cad/olivaw-drone-assembly.step` by the scripts in [`tools/`](tools/); the text lives in `tools/content_a.py` and `tools/content_b.py`. To rebuild everything after a CAD change, run `./build.sh` in this folder.
