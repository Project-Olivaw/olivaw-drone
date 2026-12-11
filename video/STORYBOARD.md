# Storyboard: Olivaw Drone

One 16:9 YouTube video, 1920 x 1080 at 30 fps. The data is `src/timeline.ts`; this page is the idea
behind it.

**Nothing is filmed yet.** The kit is in transit, so every footage slot is a placeholder that says
what to record. The cards and the explainer are drawn in code and already render.

## Concept

**"My own flight controller."** The viewer first sees a small caged drone on a rig, propellers
spinning, shrugging off a tap. Then they understand what a flight controller does (tilt, push back,
500 times a second) and why new firmware meets the drone on a tether, not in the air. At the end
they can build the same kit, cage and rig, and run the same checks.

- **Voice:** short lines in English, one idea each. Lines are in `SHOTLIST.md`.
- **Look:** the assembly manual, moving.
- **Rule:** no shot shows propellers on a drone that is being flashed, plugged into USB or
  bench-tested by hand. Propellers appear only in the stock flight and on the rig, and a hand is on
  the switch in every rig shot.

## Reads

| When | Segment | The viewer must understand |
| --- | --- | --- |
| 0:00 | Hook (footage) | it holds itself level, on a rig, with code written for it |
| 0:12 | Title | what this is |
| 0:17 | How it stays level (drawn) | tilt, push back with the low side; four steps, 500 Hz; tether first |
| 0:38 | Parts | a cheap kit plus a few prints; the battery is bought apart |
| then | Fit test, kit, cage | the board is the frame; a switch is added; propellers go on last |
| then | Stock flight (footage) | the hardware is proven with known-good firmware before ours runs |
| then | Rig build | one axis, two bearings, stops at 35 degrees |
| then | Motor map, bring-up (footage) | every output and sign is checked with the propellers off |
| then | Rig test, the failure, the fix (footage) | the rig is where it is allowed to go wrong |
| end | End card | where the files are; free flight comes later |

## Filming notes

- Camera above the table looking down for build steps, on a plain light surface.
- Keep the top-left and both bottom corners free of anything important: overlays sit there.
- One step per clip. Start recording, wait a second, do the step once, slowly, wait a second.
- Rig shots: camera to the side of the propeller plane, never in it. Eye protection on.
- The `fail` slot is whatever really goes wrong first. Do not stage it and do not cut it.
