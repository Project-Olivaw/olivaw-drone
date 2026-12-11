"""Manual content, first half: overview, parts, fit test, inserts, the switch lead. See build_docs.py for the block types."""

# key -> (label, picture or screw length)
CATALOG = {
    "M3x8": ("M3 x 8", 8), "M3x12": ("M3 x 12", 12), "M3x16": ("M3 x 16", 16), "insert": ("M3 insert", "insert"),
    "guard": ("propeller cage", "part-guard"), "base": ("rig base", "part-rig_base"), "upright": ("rig upright", "part-rig_upright"),
    "cradle": ("rig cradle", "part-rig_cradle"), "pad": ("TPU pad", "part-rig_pad"), "fit": ("fit test", "part-fit_test"),
    "623": ("623ZZ", "part-brg_623"), "kit": ("board, feet, motors", "part-kit"), "battery": ("1S battery", "part-battery"),
    "motor": ("motor", "part-motor"), "prop": ("propeller", "part-prop"), "strap": ("10 mm strap", "part-strap"),
}

BLOCKS = [
    ("h", "How this manual works"),
    ("warn", "**Drawn before the kit arrived.** Nothing in this manual has been built. The drone is an ESP-Drone clone "
             "bought as a kit; its pictures here are simple blocks drawn from Espressif's published design, and the "
             "clone may differ. Every size taken from that design and not from the real parts is marked `[measure]` in "
             "[`hardware/params.toml`](../../hardware/params.toml). Measure, correct the file, rebuild the CAD, then print."),
    ("p", "Four small builds. Do them in this order."),
    ("img", "map", 0.62),
    ("table", ["", "Build", "What you make"], [
        ["**A**", "The drone kit", "feet and motors on the board, the switch lead, the battery"],
        ["**B**", "Cage and propellers", "the printed cage clipped on; propellers last, and only when a step says so"],
        ["**C**", "The tether rig", "base, two uprights with bearings, the cradle that rolls between them"],
        ["**D**", "Drone on the rig", "strapped down, level, free to roll 35 degrees each way and nothing else"]]),
    ("p", "In every picture the **coloured** parts are the ones you add in that step. **Pale** parts are already "
          "there. A blue arrow shows the way a part goes on."),
    ("screws",),
    ("warn", "**Four rules, from the project roadmap.** Fly Espressif's stock firmware first. Our own firmware never flies "
             "free before it passes the tethered bench. Propellers off for every firmware test that is not a thrust test. "
             "Keep one way to cut power that does not depend on the firmware: the switch lead of step A3."),

    ("h", "Parts"),
    ("p", "Printed parts. The number is how many you need. Print settings and masses: "
          "[`hardware/cad/CAD_REPORT.md`](../../hardware/cad/CAD_REPORT.md)."),
    ("parts", [(1, "fit"), (1, "guard"), (1, "base"), (2, "upright"), (1, "cradle"), (1, "pad")]),
    ("note", "Everything is PETG except the pad, which is TPU. The cage is thin on purpose: two perimeters, no supports."),
    ("p", "Bought parts. The kit comes **without a battery**."),
    ("parts", [(1, "kit"), (4, "prop"), (1, "battery"), (2, "623"), (1, "strap")]),
    ("table", ["Hardware", "Qty", "Where"], [
        ["M3 x 16", "1", "ballast under the cradle"],
        ["M3 x 12", "2", "pivot axles, through the bearings into the cradle"],
        ["M3 x 8", "4", "uprights to the base"],
        ["M3 heat-set insert", "7", "4 in the uprights, 2 in the cradle ends, 1 under the cradle"],
        ["623ZZ bearing, 3 x 10 x 4 mm", "2", "one in each upright"],
        ["10 mm hook-and-loop strap", "1", "holds the drone on the cradle"],
        ["JST PH 2.0 connector sets", "2", "the switch lead"],
        ["Slide or rocker switch, 5 A DC or more", "1", "the switch lead"]]),
    ("p", "To buy, because the kit does not bring them: a **1S (3.7 V) LiPo of 300 to 380 mAh** with a PH 2.0 plug, a 1S "
          "charger, the switch, the strap. The full list with notes: [`hardware/bom.md`](../../hardware/bom.md)."),
    ("warn", "**Never a 2S pack.** 7.4 V destroys the 3.7 V motors and the board."),
    ("p", "Tools: 2 mm hex key, soldering iron (inserts, switch lead), multimeter, calipers, a scale that reads 0.01 g, "
          "heat-shrink tube, a LiPo-safe bag for charging."),

    ("h", "Fit test"),
    ("p", "One small print that tells you if your printer and the real parts agree with the drawing, before you print "
          "the cage and the rig. Nothing gets built onto it."),
    ("step", "T1", "Bearing, insert, motor", "`fit_test`, PETG", [(1, "fit"), (1, "623"), (1, "insert"), (1, "motor")], "fit-test",
     "Push the 623ZZ into the round seat with your thumb. Set an insert into the small hole with the soldering iron. "
     "Snap one motor into the open clip: this is the same clip the cage has.", 6.4),
    ("good", "**Good:** the bearing goes in with a firm push, stops flush and does not fall out; its inner ring still spins. "
             "The insert sits flush and straight. The motor snaps in, does not slide when you shake the piece, and comes "
             "out again without white marks in the plastic."),
    ("table", ["If", "Then", "Change in `hardware/params.toml`"], [
        ["the bearing drops in or falls out", "seat too loose", "`[bearing] press_fit_undersize_mm` from 0.05 to 0.10"],
        ["the bearing will not go in, or feels rough afterwards", "seat too tight", "`[bearing] press_fit_undersize_mm` from 0.05 to 0.00"],
        ["the motor slides in the clip", "clip too loose", "`[guard] clip_grip_mm` up by 0.1"],
        ["the clip cracks or the motor will not go in", "clip too tight", "`[guard] clip_grip_mm` down by 0.1"],
        ["the motor is not 7.0 mm across", "the kit differs", "`[motors] can_diameter_mm`: the measured value"]]),
    ("note", "After any change: `cd hardware/cad && ./cad.sh`, then print the fit test again."),

    ("h", "Heat-set inserts"),
    ("p", "Seven M3 inserts. Iron at about 230 degrees C for PETG, a tip that fits inside the insert, no force: let the "
          "heat do it, stop when the insert is flush, and press it flat against something cold while it sets."),
    ("step", "I1", "Uprights", "2 times", [(2, "upright"), (4, "insert")], "inserts-upright",
     "Two inserts into the foot of each upright, from below. They take the screws that come up through the base.", 6.0),
    ("step", "I2", "Cradle", "", [(1, "cradle"), (3, "insert")], "inserts-cradle",
     "One insert into each end of the cradle, on the pivot line: these are the axles' threads. One insert into the "
     "underside of the long bar, for the ballast screw. The picture looks at the cradle from below.", 5.6),
    ("good", "**Good:** a screw runs into every insert by hand and stands square to the face."),
]
