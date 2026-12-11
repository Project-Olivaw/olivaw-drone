/**
 * The whole video as data. A `slot` is a piece of your footage: it shows a placeholder until
 * footage/<id>.mp4 exists. A `card` is drawn in code. Build steps come from the assembly manual
 * (docs/manual/steps.json), so the video and the manual cannot drift apart.
 *
 * Nothing is filmed yet: the kit has not arrived. Every slot below is a placeholder.
 */
import stepsJson from "../../docs/manual/steps.json";
import { C } from "./kit/theme";
import { Seg, Step, card, slot, stepSegments } from "./kit/types";

/** What to film and what to say for each manual step. Steps not listed are left out of the video. */
const SHOTS: Record<string, [film: string, say: string]> = {
  T1: ["Bearing into the test piece by thumb, then a motor snapped into the clip and shaken", "One small print first. If a motor snaps into this clip, the cage will fit."],
  A1: ["Top view: the bare board, feet snapped off the panel and fitted", "The circuit board is the frame."],
  A2: ["Top view: four motors fitted and connected, no propellers anywhere in the frame", "Four brushed motors. Two turn each way."],
  A3: ["Close-up: multimeter on the switch lead, then switch off, lead into the board, battery into the lead", "I add a switch to the battery lead. The off switch must not depend on my code."],
  B1: ["Side view: hold the drone, push the cage up from below until the four clips snap", "A printed cage clips onto the motors."],
  B2: ["Close-up of the A and B marks, then four propellers pressed on", "Propellers go on last, and come off for every test that does not need them."],
  C1: ["Bearing pressed into each upright", "Now the rig. Two small bearings."],
  C4: ["Cradle offered up to the upright, peg into the slot, axle screw in", "A cradle that can roll, and nothing else."],
  C5: ["Second upright on, then swing the empty cradle to both stops", ""],
  D2: ["Drone on the pad, strap through the slots and pulled firm", "The drone is strapped to it."],
  D3: ["Roll the drone to both stops by hand and let go", "Thirty-five degrees each way. That is all it gets, for now."],
};

const CHAPTER: Record<string, [name: string, makes: string]> = {
  T: ["Fit test", "one small print first"],
  A: ["The kit", "board, feet, motors, a switch"],
  B: ["Cage and propellers", "printed cage, props last"],
  C: ["Tether rig", "one axis on two bearings"],
  D: ["Drone on the rig", "strapped down, free to roll"],
};

const builds = stepSegments(stepsJson as Step[], {
  shots: SHOTS,
  chapters: CHAPTER,
  noCard: ["T"],
  after: {
    B2: [
      slot({ id: "stock-flight", chapter: "Cage and propellers", secs: 14, title: "Stock firmware first",
        film: "Wide: first hover with Espressif's stock firmware and the phone app, cage on. Keep the wobble in", say: "First it flies with the firmware it was designed for. Now I know the hardware works." }),
    ],
  },
});

export const TIMELINE: Seg[] = [
  slot({ id: "hook", chapter: "Intro", secs: 12, film: "The drone on the rig, propellers spinning, holding level. A finger taps one side; it comes back", say: "This drone runs a flight controller I wrote from scratch. Before it flies free, it has to pass this." }),
  card("title", "Intro", "title", "Olivaw Drone", "Own flight controller in Rust", 5),
  card("how", "How it works", "how", "How it stays level", "", 21, "Five hundred times a second: measure the tilt, decide how fast to turn back, and share that between four motors."),
  card("parts", "Parts", "parts", "What you need", "", 9, "A kit, a battery, and a few printed parts."),
  ...builds,
  card("motor-map", "Our firmware", "pairs", "Which output drives which motor", "", 13, "Propellers off. One motor at a time, I check that each output drives the motor I think it does.", {
    pairs: {
      left: "Output",
      right: "Motor",
      rows: [
        ["GPIO 5", "M1 front right", C.blue],
        ["GPIO 6", "M2 back right", C.orange],
        ["GPIO 3", "M3 back left", C.blue],
        ["GPIO 4", "M4 front left", C.orange],
      ],
      note: "Espressif's pin map. A clone may differ: checked on the real board before a propeller goes on.",
    },
  }),
  slot({ id: "bring-up", chapter: "Our firmware", secs: 14, title: "Bring-up, props off", film: "Screen and drone in one shot, NO propellers: flash, telemetry moving as the drone is tilted by hand, then each motor spun alone", say: "Tilt it: the numbers follow. Spin motor one: motor one spins." }),
  slot({ id: "rig-step", chapter: "On the rig", secs: 16, title: "Tethered test", film: "Rig clamped to the table, hand on the switch, propellers on: arm, hold level, a ten degree step each way", say: "Now propellers on, throttle capped, hand on the switch." }),
  slot({ id: "fail", chapter: "On the rig", secs: 12, title: "What went wrong", film: "The first thing that goes wrong on the rig, uncut: an oscillation, a flip to the stop, a reset. Then the switch", say: "It did not work the first time. This is what the rig is for." }),
  slot({ id: "rig-tap", chapter: "On the rig", secs: 12, title: "After the fix", film: "Same shot after the fix: level hold, a tap with a pencil, recovery. Then pull the Wi-Fi: motors ramp down by themselves", say: "Level, a tap, and back. And if the link drops, it lands itself." }),
  card("end", "On the rig", "end", "Build your own", "", 10, "Firmware, simulator, CAD and manual are on GitHub. Free flight is the next video."),
];
