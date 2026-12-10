"""The gains come from the model and keep their margins when the model is wrong."""

import math

import numpy as np
import pytest

from drone_sim.design import W, design, margins, pid, plant, rate_loop, report
from drone_sim.mixer import allocation, mix, wrench
from drone_sim.params import G, load

P = load()


def test_mass_and_inertia_by_hand():
    # derivations/01: 14 g board + 9.5 g battery + 8 g cage + 4 * (5 + 1 + 0.5) g corners = 57.5 g
    assert P.mass_kg == pytest.approx(0.0575)
    # the four corner masses alone give 4 * 6.5 g * (42.25 mm)^2 = 4.64e-5 kg m^2 about x: most of Ixx
    corners = 4 * 0.0065 * 0.04225**2
    assert corners == pytest.approx(4.64e-5, rel=1e-3)
    ixx, iyy, izz = P.inertia_kg_m2
    assert corners < ixx < 1.7 * corners
    assert iyy == pytest.approx(ixx, rel=0.02) and 1.8 * ixx < izz < 2.1 * ixx


def test_hover_needs_a_bit_over_half_the_thrust():
    assert P.hover_fraction == pytest.approx(0.0575 * G / 1.0, rel=1e-6)
    assert 0.45 < P.hover_fraction < 0.65, "over 0.65 there is no thrust left to control with"


def test_kp_gives_unity_gain_at_the_chosen_crossover():
    g, c = design(P), P["control"]
    tau, delay = P["motors"]["time_constant_s"], c["loop_delay_ms"] / 1000
    m = margins(rate_loop(g, tau, delay))
    assert m.crossover_rad_s == pytest.approx(c["rate_crossover_rad_s"], rel=0.01)
    assert g.rate_kd == pytest.approx(g.rate_kp * tau)                       # the zero sits on the motor pole
    assert g.rate_ki == pytest.approx(g.rate_kp * c["rate_crossover_rad_s"] / c["integral_ratio"])
    assert g.angle_kp == pytest.approx(c["rate_crossover_rad_s"] / c["angle_bandwidth_ratio"])


def test_phase_margin_by_hand():
    # derivations/04: at 40 rad/s with the motor pole cancelled, the loop is an integrator (-90 deg),
    # the delay (40 * 0.005 rad = -11.5 deg), the PI corner (-atan(1/8) = -7.1 deg) and the derivative
    # filter, which takes back a little of the cancellation: about 69 deg of margin in all.
    g = design(P)
    m = margins(rate_loop(g, 0.040, 0.005))
    by_hand = 90 - math.degrees(40 * 0.005) - math.degrees(math.atan(1 / 8))
    assert by_hand == pytest.approx(71.4, abs=0.1)
    assert m.phase_deg == pytest.approx(by_hand, abs=3.0)


def test_every_margin_meets_the_requirement():
    c = P["control"]
    for name, m in report(P).items():
        assert m.phase_deg >= c["phase_margin_min_deg"], name
        assert m.gain_db >= c["gain_margin_min_db"], name


def test_margins_of_a_known_loop():
    # 1/s with a delay of 0.5 s: crossover 1 rad/s, phase margin 90 - 28.6 deg, gain margin 20 log10(pi) dB
    loop = plant(W, 1e-9, 0.5) * pid(W, 1.0, 0.0, 0.0, 1e9)
    m = margins(loop)
    assert m.crossover_rad_s == pytest.approx(1.0, rel=1e-3)
    assert m.phase_deg == pytest.approx(90 - math.degrees(0.5), abs=0.1)
    assert m.gain_db == pytest.approx(20 * math.log10(math.pi), abs=0.1)


def test_allocation_inverts_the_wrench():
    a = allocation(P)
    assert a.roll[2] == pytest.approx(1 / (4 * 0.04225)) and a.roll[0] == -a.roll[2]
    out, saturated = mix(a, 0.5, (1.5e-3, -1.0e-3, 3.0e-4))
    thrust, torque = wrench(P, out)
    assert not saturated and thrust == pytest.approx(0.5)
    assert np.allclose(torque, (1.5e-3, -1.0e-3, 3.0e-4), atol=1e-9)


def test_saturated_mixing_keeps_roll_and_sheds_yaw():
    a = allocation(P)
    out, saturated = mix(a, 0.56, (2.0e-3, 0.0, 5.0e-3))
    _, torque = wrench(P, out)
    assert saturated and out.min() >= 0 and out.max() <= a.max_thrust_n + 1e-12
    assert torque[0] == pytest.approx(2.0e-3) and 0 < torque[2] < 5.0e-3
