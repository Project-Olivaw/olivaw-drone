"""Pictures for the cover, the map, the parts pages, the fit test and the inserts."""
import os
import shutil

from scene import shot

DRONE = "pcb_frame_1 pcb_foot_* blk_module blk_bat_plug bat_pack ref_motor_[1-4] ref_shaft_[1-4] ref_prop_[1-4]"
BARE = "pcb_frame_1 pcb_foot_* blk_module blk_bat_plug ref_motor_[1-4] ref_shaft_[1-4]"     # no battery, no propellers
CAGE = "guard_1"
UP1 = "rig_upright_1 brg_623_1 ins_base_[12]"
UP2 = "rig_upright_2 brg_623_2 ins_base_[34]"
CRADLE = "rig_cradle_1 rig_pad_1 ins_axle_* ins_ballast scr16_ballast"
RIG = "rig_base_1 scr8_base_* scr12_axle_* " + UP1 + " " + UP2 + " " + CRADLE
ALL = DRONE + " " + CAGE + " " + RIG + " stp_strap"
VIEW = (0.75, -1.3, 0.8)

THUMBS = {  # name -> (pattern, view)
    "guard": (CAGE, (0.6, -1.2, 1.3)), "rig_base": ("rig_base_1", (0.8, -1.3, 1.1)),
    "rig_upright": ("rig_upright_2", (1.3, -0.9, 0.6)), "rig_cradle": ("rig_cradle_1", (0.7, -1.3, 1.0)),
    "rig_pad": ("rig_pad_1", (0.7, -1.3, 1.2)), "fit_test": ("fit_test_1", (0.5, -1.3, 1.2)),
    "brg_623": ("brg_623_1", (1.3, -0.8, 0.5)), "kit": (BARE, (0.6, -1.2, 1.1)),
    "battery": ("bat_pack", (0.8, -1.3, 1.0)), "motor": ("ref_motor_1 ref_shaft_1", (1, -1.3, 0.5)),
    "prop": ("ref_prop_2", (0.4, -1.0, 1.4)), "strap": ("stp_strap", (1.2, -1.0, 0.5)),
}


def render(P, out, root):
    o = lambda n: os.path.join(out, n + ".png")  # noqa: E731
    for name in ("01-motor-layout", "02-wiring", "03-switch-lead"):       # drawn by hardware/schematics/gen_wiring.py
        shutil.copy(os.path.join(root, "hardware", "schematics", name + ".png"), o(name))
    shot(P, o("hero"), old=ALL, pale=False, view=VIEW, size=(1700, 1200))
    shot(P, o("hero-drone"), old=DRONE + " " + CAGE, pale=False, view=(0.6, -1.2, 1.0), size=(1500, 1100))
    shot(P, o("map"), pale=False, view=VIEW, size=(1700, 1900), new=[
        ("rig_base_1 scr8_base_* scr12_axle_* " + UP1 + " " + UP2, (0, 0, 0)),
        (CRADLE + " stp_strap", (0, 0, 55), (0, 0, 0), "none"),
        (CAGE, (0, 0, 135), (0, 0, 0), "none"),
        (BARE + " bat_pack", (0, 0, 215), (0, 0, 0), "none"),
        ("ref_prop_[1-4]", (0, 0, 250), (0, 0, 0), "none")],
        labels=[("A  the drone kit", (-46, -46, 300), (-250, -20)), ("B  the cage", (-73, 0, 223), (-230, 10)),
                ("B  propellers, last", (42, 42, 345), (190, -40)),
                ("C  the rig: base, 2 uprights, cradle", (-95, -35, 4), (-120, 90)),
                ("cradle", (82, 0, 150), (170, 20))], lsize=40)
    for name, (pat, view) in THUMBS.items():
        shot(P, o("part-" + name), old=pat, pale=False, view=view, size=(700, 600))
    # the fit test piece on the bench
    v = (0.5, -1.3, 1.1)
    shot(P, o("fit-test"), old="fit_test_1", view=v, size=(1300, 800), new=[
        ("brg_fit", (0, 0, 22)), ("ins_fit", (0, 0, 22)), ("ref_motor_fit", (0, 0, 30))],
        labels=[("623ZZ bearing", (9, 8, 30), (-120, -50)), ("M3 insert", (25, 8, 30), (0, -80)),
                ("a motor", (41.65, 8, 44), (120, -30))])
    # heat-set inserts
    shot(P, o("inserts-upright"), old="rig_upright_2", view=(1.2, -1.0, 0.45), size=(1100, 900),
         new=[("ins_base_[34]", (0, 0, -22), (0, 0, 0), "each")],
         labels=[("2 inserts, from below", (-84, 0, -14), (150, 40))])
    shot(P, o("inserts-cradle"), old="rig_cradle_1", view=(0.9, -1.2, -0.55), size=(1500, 900), new=[
        ("ins_axle_1", (24, 0, 0)), ("ins_axle_2", (-24, 0, 0)), ("ins_ballast", (0, 0, -22))],
        labels=[("axle insert", (104, 0, 85), (90, -60)), ("axle insert", (-104, 0, 85), (-90, -60)),
                ("ballast insert, underside", (32, 0, 52), (60, 90))])
