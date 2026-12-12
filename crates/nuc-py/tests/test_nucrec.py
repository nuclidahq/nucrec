"""Tests of the Python bindings: conversions, errors and agreement with the Rust results.

Physics laws are tested in the Rust crates. Here each binding is called at least once, and the
values are checked against independent references where the binding computes something.
"""

import math

import pytest

import nucrec
from nucrec import ConstantTemperature, Nuclide


def test_version():
    assert nucrec.__version__.count(".") == 2


def test_nuclide_from_name_and_za():
    fe = Nuclide("Fe56")
    assert (fe.z, fe.n, fe.a, fe.isomer, fe.za, fe.symbol) == (26, 30, 56, 0, 26056, "Fe")
    assert str(fe) == "Fe56"
    assert repr(fe) == "Nuclide('Fe56')"
    assert Nuclide("56fe") == fe
    assert Nuclide.from_za(26, 56) == fe
    am = Nuclide.from_za(95, 242, 1)
    assert str(am) == "Am242m"
    assert am != fe
    assert fe < am
    assert fe <= am and am > fe and am >= fe and fe <= fe
    assert fe != "Fe56" and not fe == 26056  # other types are never equal
    with pytest.raises(TypeError):
        fe < 26056  # noqa: B015 - no order with other types
    assert len({fe, Nuclide("Fe-56"), am}) == 2


@pytest.mark.parametrize("name", ["Xx12", "Fe20", ""])
def test_nuclide_bad_name(name):
    with pytest.raises(ValueError):
        Nuclide(name)


def test_nuclide_bad_za():
    with pytest.raises(ValueError, match="A = 20"):
        Nuclide.from_za(26, 20)
    with pytest.raises(ValueError, match="isomer"):
        Nuclide.from_za(26, 56, 12)


def test_particles():
    rows = nucrec.particles()
    assert [r["symbol"] for r in rows] == ["g", "n", "p", "d", "t", "h", "a"]
    n = rows[1]
    assert (n["z"], n["a"], n["spin"], n["parity"]) == (0, 1, 0.5, 1)
    # CODATA 2022 neutron mass, NIST: 939.565 421 94(48) MeV
    assert n["mass_mev"] == pytest.approx(939.56542194, abs=1e-8)
    assert rows[0]["parity"] == -1  # photon


def test_constants():
    rows = {r["name"]: r for r in nucrec.constants()}
    # CODATA 2022, NIST: hbar c = 197.326 980 4... MeV fm (exact inputs), 1/alpha = 137.035 999 177(21)
    assert rows["hbar c"]["value"] == pytest.approx(197.3269804, rel=1e-9)
    assert rows["hbar c"]["unit"] == "MeV fm"
    alpha = rows["fine-structure constant"]
    assert 1.0 / alpha["value"] == pytest.approx(137.035999177, rel=1e-11)
    assert alpha["uncertainty"] > 0.0


def test_models():
    ctm = next(m for m in nucrec.models() if m["id"] == "ctm")
    assert ctm["kind"] == "level-density"
    assert "Gilbert" in ctm["reference"]
    assert [p["name"] for p in ctm["parameters"]] == ["T", "E0", "sigma2"]
    assert ctm["parameters"][0]["unit"] == "MeV"


def make_ctm(**kw):
    args = dict(temperature_mev=(1.3, 0.05), e0_mev=0.4, sigma2=9.0)
    args.update(kw)
    return ConstantTemperature(Nuclide("Fe56"), **args)


def test_ctm_formula():
    # Gilbert and Cameron (1965): rho(Ex) = exp((Ex - E0)/T) / T, computed here independently.
    m = make_ctm()
    for ex in [0.0, 2.0, 7.5]:
        assert m.total(ex) == pytest.approx(math.exp((ex - 0.4) / 1.3) / 1.3, rel=1e-14)
    assert m.total(-0.5) == 0.0


def test_ctm_spin_parity():
    m = make_ctm()
    ex = 5.0
    # Spin distribution (Ericson 1960): (2J+1)/(2 s2) exp(-(J+1/2)^2 / (2 s2)), half per parity.
    j = 3
    expected = 0.5 * (2 * j + 1) / 18.0 * math.exp(-((j + 0.5) ** 2) / 18.0) * m.total(ex)
    assert m.spin_parity(ex, 3.0, 1) == pytest.approx(expected, rel=1e-14)
    assert m.spin_parity(ex, 3.0, -1) == m.spin_parity(ex, 3.0, 1)
    assert m.spin_parity(ex, 2.5, 1) == 0.0  # half-integer J in an even-A nucleus
    with pytest.raises(ValueError, match="parity"):
        m.spin_parity(ex, 3.0, 0)
    with pytest.raises(ValueError, match="spin"):
        m.spin_parity(ex, 0.3, 1)


def test_ctm_metadata_and_parameters():
    m = make_ctm()
    assert m.nuclide == Nuclide("Fe56")
    assert m.info["id"] == "ctm"
    assert m.parameters["T"] == (1.3, 0.05, "MeV", "user input")
    assert m.parameters["sigma2"] == (9.0, 0.0, "", "user input")


def test_ctm_bad_parameters():
    with pytest.raises(ValueError, match="must be > 0"):
        make_ctm(temperature_mev=-1.0)
    with pytest.raises(ValueError, match="uncertain"):
        make_ctm(e0_mev=(0.4, -0.1))
    with pytest.raises(ValueError, match="uncertain"):
        make_ctm(sigma2=(9.0, float("nan")))
    with pytest.raises(ValueError, match="uncertain"):
        make_ctm(temperature_mev=(float("inf"), 0.1))
    with pytest.raises(TypeError):
        make_ctm(sigma2="nine")
