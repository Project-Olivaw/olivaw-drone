"""Pictures for the builds: A the drone kit, B cage and propellers, C the rig, D the drone on the rig."""
import os

from scene import shot
from shots_a import BARE, CAGE, CRADLE, DRONE, RIG, UP1, UP2

DV = (0.6, -1.2, 1.0)          # looking at the drone
RV = (0.75, -1.3, 0.8)         # looking at the rig
PIVOT = (0.0, 0.0, 85.0)
ROLL_DEG = 35.0


def rolled(P):
    """A copy of the parts with everything that rolls turned to the stop."""
    moving = set()
    from scene import pick
    for pat in (DRONE, CAGE, CRADLE, "stp_strap"):
        moving.update(pick(P, pat))
    return {n: (m.rotate_x(ROLL_DEG, point=PIVOT, inplace=False) if n in moving else m) for n, m in P.items()}


def render(P, out, root):
    o = lambda n: os.path.join(out, n + ".png")  # noqa: E731
    board = "pcb_frame_1 blk_module blk_bat_plug"
    # A: the kit
    shot(P, o("a1"), old=board, view=(0.6, -1.2, 0.45), size=(1400, 1000),
         new=[("pcb_foot_*", (0, 0, -30), (0, 0, 0), "each")])
    shot(P, o("a2"), old=board + " pcb_foot_*", view=DV, size=(1400, 1000),
         new=[("ref_motor_%d ref_shaft_%d" % (k, k), (0, 0, 32)) for k in (1, 2, 3, 4)],
         labels=[("M1", (42, -42, 112), (80, 10)), ("M2", (-42, -42, 112), (-80, -10)),
                 ("M3", (-42, 42, 112), (-80, -20)), ("M4", (42, 42, 112), (80, -20))])
    shot(P, o("a3"), old=BARE, view=DV, size=(1400, 1000), new=[("bat_pack", (0, 0, 30))],
         labels=[("battery header: check + and -", (-20, 0, 90), (-230, 90))])
    # B: cage, then propellers
    shot(P, o("b1"), old=BARE + " bat_pack", view=(0.6, -1.2, 0.5), size=(1500, 1150), new=[(CAGE, (0, 0, -45))],
         labels=[("clips snap onto the motor cans", (42, -42, 36), (120, 170)),
                 ("the gap in each top hoop faces the board", (-20, -20, 53), (-560, 190))])
    shot(P, o("b2"), old=BARE + " bat_pack " + CAGE, view=DV, size=(1500, 1150),
         new=[("ref_prop_%d" % k, (0, 0, 26)) for k in (1, 2, 3, 4)],
         labels=[("B", (42, -62, 121), (110, 20)), ("A", (-42, -42, 124), (-70, -20)),
                 ("B", (-42, 42, 124), (-70, -30)), ("A", (42, 42, 124), (70, -30)), ("front", (60, 0, 85), (150, 70))])
    # C: the rig
    shot(P, o("c1"), old="rig_upright_1 rig_upright_2 ins_base_*", view=(0.4, -1.3, 0.7), size=(1500, 900),
         new=[("brg_623_1", (-26, 0, 0)), ("brg_623_2", (26, 0, 0))],
         labels=[("seat on the inner face", (60, 0, 85), (-40, -120))])
    shot(P, o("c2"), old="rig_base_1", view=RV, size=(1500, 1050),
         new=[(UP1, (0, 0, 34), (0, 0, 0), "none"), ("scr8_base_[12]", (0, 0, -30), (0, 0, 0), "each")],
         arrows=[((98, 0, 36), (98, 0, 8))], labels=[("stop peg points inwards", (77, 0, 135), (-230, -40))])
    shot(P, o("c3"), old="rig_cradle_1 ins_axle_* ins_ballast", view=(0.75, -1.3, 0.55), size=(1500, 950),
         new=[("rig_pad_1", (0, 0, 26)), ("scr16_ballast", (0, 0, -28))],
         labels=[("TPU pad", (0, 0, 110), (-130, -50)), ("ballast screw: leave 12 mm out", (32, 0, 36), (200, 50))])
    shot(P, o("c4"), old="rig_base_1 scr8_base_[12] " + UP1, view=RV, size=(1600, 1050),
         new=[(CRADLE, (-34, 0, 0), (0, 0, 0), "none"), ("scr12_axle_1", (30, 0, 0))],
         arrows=[((42, -34, 85), (74, -34, 85))], labels=[("peg into the curved slot", (40, 0, 99), (-60, -150))])
    shot(P, o("c5"), old="rig_base_1 scr8_base_[12] scr12_axle_1 " + UP1 + " " + CRADLE, view=(-0.75, -1.3, 0.8), size=(1600, 1050),
         new=[(UP2, (-30, 0, 0)), ("scr12_axle_2", (-62, 0, 0)), ("scr8_base_[34]", (0, 0, -30), (0, 0, 0), "each")])
    # D: the drone on the rig
    shot(P, o("d1"), old=RIG, view=RV, size=(1600, 1250), new=[(DRONE + " " + CAGE, (0, 0, 55))],
         labels=[("front of the drone towards this upright", (90, 0, 60), (230, 30))])
    shot(P, o("d2"), old=RIG + " " + DRONE + " " + CAGE, view=(0.25, -1.3, 0.75), size=(1600, 1150),
         new=[("stp_strap", (0, 0, 0))],
         labels=[("strap: through both slots, over the battery", (0, -25, 90), (-330, 330))])
    R = rolled(P)
    shot(R, o("d3"), old=RIG + " " + DRONE + " " + CAGE + " stp_strap", pale=False, view=(1.3, -0.35, 0.3), size=(1500, 1150),
         labels=[("35 degrees: the peg is at the end of its slot", (90, -8, 96), (420, -380))])
