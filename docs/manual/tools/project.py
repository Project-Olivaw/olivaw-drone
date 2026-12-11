"""What this manual is about. Everything project-specific that the shared tools need lives here."""
NAME = "Olivaw Drone"
SUBTITLE = "An ESP32-S3 micro quadcopter kit, a printed propeller cage and a one-axis tether rig"
SUMMARY = ("An ESP-Drone clone kit (the circuit board is the frame, four brushed motors), a printed propeller "
           "cage and a one-axis tether rig for testing our own flight controller. "
           "6 printed pieces, 2 bearings, 7 screws, 7 inserts. Drawn before the kit arrived: nothing here was built yet.")
AUTHOR = "Juan Manuel Young Hoyos"
HANDLE = "@Youngermaster"
VERSION = "0.1"
PLACE_DATE = "Medellín, December 2026"
REPO = "https://github.com/Project-Olivaw/olivaw-drone"
KEYWORDS = "quadcopter, ESP32-S3, ESP-Drone, flight controller, Rust, tether rig, 3D printing"
PDF = "olivaw-drone-assembly-manual.pdf"
STEP = "hardware/cad/olivaw-drone-assembly.step"          # from the repository root

# (label, link, what is there): cover, About page, top of the Markdown manual
LINKS = [
    ("This robot", REPO, "This robot: CAD, firmware, simulator, bill of materials, this manual"),
    ("ESP-Drone", "https://github.com/espressif/esp-drone", "Espressif's ESP-Drone: the design the kit clones, and its stock firmware"),
    ("Project Olivaw", "https://github.com/Project-Olivaw", "Everything else in Project Olivaw"),
]
FACTS = [("Pieces", "6 printed (PETG, TPU), 2 bearings, 7 screws, 7 inserts, 1 kit"),
         ("Status", "Designed and simulated. Not built yet.")]

CONTENT_MODULES = ["content_a", "content_b"]
SHOT_MODULES = ["shots_a", "shots_b"]

# part-name prefix -> colour, first match wins. Screws, inserts and bearings are coloured by the kit.
COLORS = [
    ("guard", "#f28c28"), ("rig_base", "#6f7c89"), ("rig_upright", "#8d99a6"), ("rig_cradle", "#3b4652"),
    ("rig_pad", "#22272c"), ("fit_", "#8d99a6"),
    ("pcb_frame", "#1f6f54"), ("pcb_foot", "#2a8f6c"), ("blk_module", "#c9ced3"), ("blk_", "#f4f1e8"),
    ("bat_", "#3a66c4"), ("ref_motor", "#b9c0c7"), ("ref_shaft", "#fbfbfb"), ("ref_prop_1", "#22272c"),
    ("ref_prop_3", "#22272c"), ("ref_prop", "#e8622a"), ("stp_", "#35b6c9"),
]


def extra_parts(parts):
    """Parts the STEP file does not carry: the fit test piece and what goes into it."""
    import hardware
    return hardware.extra(parts)
