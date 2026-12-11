"""Manual content, second half: the four builds and the first run."""

BLOCKS = [
    ("h", "A. The drone kit"),
    ("p", "Espressif's assembly guide for the original design is the reference for the kit itself: "
          "[ESP-Drone, get started](https://docs.espressif.com/projects/espressif-esp-drone/en/latest/gettingstarted.html). "
          "The steps below are what that design needs. The repository's guide has the detail and the checks: "
          "[`docs/02-stock-firmware-first-flight.md`](../../docs/02-stock-firmware-first-flight.md)."),
    ("step", "A1", "Feet", "", [(1, "kit")], "a1",
     "On Espressif's design the feet are pieces of the same circuit board panel: snap them off, clean the edge, and fit "
     "one under the end of each arm. How the clone's feet are held (pressed, glued or soldered) is not known yet: "
     "follow the kit's own sheet.", 6.2),
    ("step", "A2", "Motors", "props stay off", [(4, "motor")], "a2",
     "Two motors turn clockwise and two counter-clockwise; the two kinds have different wire colours. Fit each one at "
     "the end of its arm, shaft up, and connect its two wires to that arm's motor pads. Which kind goes on which arm: "
     "follow the kit's own sheet, then **check it** in the bring-up tables, with the propellers off.", 6.6),
    ("img", "01-motor-layout", 0.6),
    ("note", "This numbering and these directions are Espressif's. On a clone they are `[measure]`: the bring-up page finds "
             "out which motor each output really drives before a propeller goes on."),
    ("step", "A3", "The switch lead, then the battery", "", [(1, "battery")], "a3",
     "Make the lead of the drawing below from two PH 2.0 connector sets and the switch. Check with a multimeter that "
     "plus reaches plus. Only then: switch off, plug the lead into the board, the battery into the lead, and lay the "
     "battery on top of the board. It gets tied down in build D, or with a rubber band for free flight.", 6.0),
    ("img", "03-switch-lead", 0.8),
    ("warn", "PH 2.0 leads are sold wired both ways round. A reversed battery destroys the board at once. Measure first."),

    ("h", "B. Cage and propellers"),
    ("step", "B1", "Cage", "from below", [(1, "guard")], "b1",
     "Hold the drone above the cage. Each top hoop has a gap: turn the cage so the four gaps face the board, and the "
     "arms pass through them. Push up until the four clips snap onto the motor cans, below the board.", 6.6),
    ("good", "**Good:** all four clips are home, the cage does not rock, and the board, not the cage, carries the motors. "
             "Weigh the cage and write the number into `[mass] guard_g`: it changes the hover throttle."),
    ("step", "B2", "Propellers", "only for a thrust test or a flight", [(4, "prop")], "b2",
     "Two kinds, marked A and B on the hub. A goes on the clockwise motors (back right, front left), B on the "
     "counter-clockwise ones (front right, back left). Push each one straight down onto its shaft.", 6.6),
    ("good", "**Good:** spin each propeller by hand: it clears the top hoop all round. A propeller of the wrong kind "
             "blows air **up**. Hold a strip of paper under each one in the first thrust test."),
    ("warn", "Propellers come **off** again for flashing, for the bring-up and for anything else that is not a thrust "
             "test or a flight. Eye protection when they are on."),

    ("h", "C. The tether rig"),
    ("step", "C1", "Bearings", "", [(2, "upright"), (2, "623")], "c1",
     "Press one 623ZZ into the seat of each upright. The seat is on the face with the stop peg: the inner face.", 5.6),
    ("step", "C2", "First upright", "", [(1, "base"), (1, "upright"), (2, "M3x8")], "c2",
     "Stand one upright on the end of the base, peg towards the middle. Two M3 x 8 screws from below.", 6.4),
    ("step", "C3", "Pad and ballast", "", [(1, "cradle"), (1, "pad"), (1, "M3x16")], "c3",
     "Lay the TPU pad on the deck of the cradle, slots over slots. Run the M3 x 16 screw into the insert on the underside "
     "and leave about 12 mm of it hanging: it is the weight that makes the cradle hang level.", 5.8),
    ("step", "C4", "Cradle onto the first upright", "", [(1, "M3x12")], "c4",
     "Bring the end of the cradle up to the upright so that the stop peg enters the curved slot. One M3 x 12 screw from "
     "outside, through the bearing, into the cradle's insert. Snug, not tight: the bearing's inner ring must turn.", 6.4),
    ("step", "C5", "Second upright", "", [(1, "upright"), (1, "M3x12"), (2, "M3x8")], "c5",
     "The same on the other side: peg into the slot, axle screw through the bearing, then two M3 x 8 from below.", 6.4),
    ("good", "**Good:** the cradle swings freely, stops at about 35 degrees each way against the pegs, and comes to rest "
             "level by itself. If it rests tilted, turn the ballast screw or add a nut to it."),

    ("h", "D. Drone on the rig"),
    ("step", "D1", "Drone onto the cradle", "props off", [], "d1",
     "Set the drone on the pad, feet either side of the bar, its front towards one upright: the rig lets it **roll** and "
     "nothing else. Centre it by eye on the pivot line.", 6.8),
    ("step", "D2", "Strap", "", [(1, "strap")], "d2",
     "Thread the strap up through one slot of the deck, over the battery and down through the other. Pull it firm.", 6.6),
    ("step", "D3", "Check the travel", "by hand", [], "d3",
     "Roll the drone to both stops by hand. Nothing touches the uprights or the base. Let go: it returns to level. "
     "Clamp or tape the base to the table.", 6.6),
    ("warn", "The rig holds one axis of a 60 g drone at part throttle. It is not a cage: stand to the side, keep your "
             "hand on the switch, and keep the throttle cap of the bench tool where the guide puts it."),

    ("h", "First run"),
    ("p", "In this order. Each line is a page of the guide in [`docs/`](../../docs/00-overview.md)."),
    ("table", ["Do", "Expect"], [
        ["Charge the battery in the LiPo bag; weigh drone, battery, cage", "numbers for `params.toml`"],
        ["Stock firmware, propellers off: connect with the app", "the app sees the drone, attitude follows your hand"],
        ["Stock firmware, propellers on, outdoors or a clear room", "a short hover: the kit works"],
        ["Our firmware, propellers off: `./scripts/flash.sh`, then bring-up tables A to E", "every row filled in, every motor on its own output"],
        ["Our firmware on the rig, propellers on, throttle capped", "it holds level, takes a 10 degree step, recovers from a tap"],
        ["Switch off between every one of these", "motors stop whatever the firmware is doing"]]),
    ("table", ["If", "Fix"], [
        ["a motor spins the wrong way", "swap its two wires"],
        ["the wrong motor answers a motor test", "correct `[pins]` in `params.toml`, regenerate, flash"],
        ["it flips at once on the rig", "a propeller of the wrong kind, or a motor on the wrong output: props off, bring-up table again"],
        ["it oscillates on the rig", "switch off; measure the thrust and the motor lag ([`docs/06-tuning.md`](../../docs/06-tuning.md)), redesign the gains"],
        ["the board resets when the motors start", "battery too small or too old, or the switch lead too thin or too long"]]),
]
