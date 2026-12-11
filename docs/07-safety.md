# 07 Safety and regulation

A 60 g drone will not break a bone. It will cut a finger, hurt an eye, and its battery can start
a fire. The rules are short so they get followed.

## The four rules

1. **Stock firmware first.** If the kit does not fly with the firmware it was designed for, our
   firmware is not the problem to solve.
2. **Propellers off** for every firmware test that is not a thrust or rig test. Most of
   [05](05-bring-up-props-off.md) is done this way on purpose.
3. **Our firmware never flies free before the tethered bench passes** ([00](00-overview.md),
   "The gate"). This repository contains no way to command free flight with it.
4. **A disarm path that does not depend on the code under test.**

## The disarm paths, from first to last

| Path | Depends on | Use |
| --- | --- | --- |
| `stop` command (Ctrl-C in the ground station) | our firmware, Wi-Fi | normal |
| Link watchdog: no setpoint for 200 ms, then level and ramp to zero in 0.8 s | our firmware | automatic |
| Tilt past 65 degrees, or IMU lost for 5 ticks: motors off | our firmware | automatic |
| Hardware watchdog: control loop silent for 250 ms resets the chip; gate pull-downs stop the motors | the chip, not our logic | automatic |
| **The switch lead**: a switch in the battery's positive wire, at arm's length | nothing but a switch | when any of the above is in doubt |
| Pull the battery plug | nothing | last resort; hands near propellers |

The board has no power switch and the motors' positive side is wired straight to the battery
(Espressif's schematic; `[measure]` on the clone). So the only path that is independent of every
line of our code is cutting the battery, and the switch lead exists to make that possible
without reaching past the propellers.

Limits of the switch lead, stated plainly:

- It is for the bench and the rig. It adds wire, resistance and weight, and it does not fly.
- Its switch must carry the full motor current (`[measure]`; buy 5 A or more).
- On USB without a battery the module runs but the motors have no supply. That is a safe way to
  work on firmware, **if** the clone follows Espressif's power path: row A10 of the bring-up
  checks it.
- During Stage 0 free flight with the stock firmware there is no switch: the cage, the room and
  the app's thrust slider are the protection.

## Around the drone

- Safety glasses whenever propellers are on. Hair tied back, no loose sleeves or cables.
- The rig's base is clamped or weighted. Nothing light on the table: the air moves it.
- One person commands. That person says "arming" aloud before arming.
- Never hold the drone in the hand with propellers on and power connected.

## The battery

- One cell only. Never the 2S packs.
- Check polarity before the first connection of every new pack.
- Charge at 1C or less, with a LiPo charger, on a surface that does not burn, in sight.
- Stop flying at the low-battery warning. Below 3.0 V per cell at rest the cell is damaged.
  The firmware refuses to arm under 3.5 V and lands itself after a second under 3.2 V.
- A puffed, dented or hot cell is finished: discharge it and take it to battery recycling.
- Store at about 3.8 V in a LiPo bag or metal box.

## Regulation in Colombia

The regulator is the Unidad Administrativa Especial de Aeronáutica Civil (Aerocivil). Its page
on unmanned aviation,
[Aviación No Tripulada (UAS/Drones)](https://www.aerocivil.gov.co/publicaciones/3958/aviacion-no-tripulada-uasdrones/),
points to the rules under the name RAC 100 and to a guide,
["ABC RAC 100 UAS"](https://www.aerocivil.gov.co/autoridad_aeronautica/publicaciones/4652/abc-rac-100-uas/).
Both links opened when this page was written (December 2026).

**The text of the regulation itself could not be opened from here, so this page does not state
what it requires**: no weight threshold, no registration rule, no distance is quoted, because
none was read at the source. Before flying outdoors, or anywhere that is not your own room,
read the current rules on Aerocivil's site or ask them. Do not take the answer from this
repository, a forum or a seller.

What this project does regardless of what the rule turns out to say: it flies indoors, in a
closed room, over a soft floor, below head height, with a cage, away from people and animals.
