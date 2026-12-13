"""Characteristic-defining power and toughness: Phase's `SetDynamicPower` and
`SetDynamicToughness` as `Modification::DefinePt`."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import registry, statics
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Node, Unsupported

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b3_define_pt.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())

# The amounts Phase counts with are read by other readers. These stand-ins return a
# known expression, so the tests see only what this reader makes of the static ability.
FORESTS = "FORESTS"
DEVOTION = "DEVOTION"


def stand_in(expression: str) -> registry.Reader:
    def reader(node: Node, build: Build) -> str:
        node.fields.clear()
        return expression

    return reader


@pytest.fixture(autouse=True)
def quantities(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setitem(registry.QUANTITIES.readers, "ObjectCount", stand_in(FORESTS))
    monkeypatch.setitem(registry.QUANTITIES.readers, "Devotion", stand_in(DEVOTION))


def static_of(name: str) -> dict[str, object]:
    abilities = CARDS[name]["static_abilities"]
    assert isinstance(abilities, list)
    return copy.deepcopy(abilities[0])


def drafted(value: dict[str, object]) -> str:
    return statics.static(value, Build()).expression()


def layer_spec(modification: str) -> str:
    return (
        "Ability::static_ability(&LayerSpec { affected: Objects::This, condition: None, "
        f"modifications: &[{modification}] }})"
    )


def test_people_of_the_woods_defines_its_toughness() -> None:
    assert drafted(static_of("People of the Woods")) == layer_spec(
        f"toughness_is(&{FORESTS})"
    )


def test_daxos_defines_its_toughness_by_devotion() -> None:
    assert drafted(static_of("Daxos, Blessed by the Sun")) == layer_spec(
        f"toughness_is(&{DEVOTION})"
    )


def test_a_power_and_a_toughness_are_one_definition() -> None:
    value = static_of("People of the Woods")
    modifications = value["modifications"]
    assert isinstance(modifications, list)
    power = copy.deepcopy(modifications[0])
    power["type"] = "SetDynamicPower"
    value["modifications"] = [power, modifications[0]]
    assert drafted(value) == layer_spec(f"pt_are(&{FORESTS}, &{FORESTS})")
    value["modifications"] = [power]
    assert drafted(value) == layer_spec(f"power_is(&{FORESTS})")


def test_a_toughness_not_characteristic_defining_is_refused() -> None:
    # Phase has no such node; this is People of the Woods's with the flag cleared, as an
    # "until end of turn" effect would say it.
    value = static_of("People of the Woods")
    value["characteristic_defining"] = False
    with pytest.raises(Unsupported) as refused:
        drafted(value)
    assert refused.value.node_kind == "SetDynamicToughness:not-cda"
