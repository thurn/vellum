"""Heroic's "Whenever you cast a spell that targets this creature" and its neighbours: the
`Targets` and `TargetsOnly` properties and the `SpellCast` trigger that holds them."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, phase_draft
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Node
from vellum_tools.phase_draft.targets import filter_of

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b2_targets_filter.json"
)


@pytest.fixture
def phase() -> dict[str, card_store.Json]:
    return cast(dict[str, card_store.Json], json.loads(FIXTURE.read_text()))


def drafted(card: card_store.Json) -> str:
    """The ability the card's one trigger becomes, read with its face's Oracle lines."""
    build = Build(oracle_lines=cast(str, card["oracle_text"]).split("\n"))
    return phase_draft.triggered(copy.deepcopy(card["trigger"]), build).expression()


def test_gnarlback_rhino_draws_for_a_spell_that_targets_it(
    phase: dict[str, card_store.Json],
) -> None:
    assert drafted(phase["gnarlback_rhino"]) == (
        "Ability::triggered(&Trigger::casts(Players::You, targets_this()))"
        ".effect(&draw(you(), 1))"
    )


def test_akroan_skyguard_is_heroic(phase: dict[str, card_store.Json]) -> None:
    assert drafted(phase["akroan_skyguard"]) == (
        "Ability::triggered(&Trigger::casts(Players::You, targets_this())).heroic()"
        ".effect(&add_counters(this(), CounterKind::PlusOne, 1))"
    )


def leyline_instants(phase: dict[str, card_store.Json]) -> card_store.Json:
    """A spell filter with the properties of Leyline of Resonance's instant half of its
    `Or` spell filter, `TargetsOnly` and `HasSingleTarget`, of any spell ("Card"): Phase's
    instant type is no permanent type the targets family reads."""
    trigger = cast(dict[str, card_store.Json], phase["leyline_of_resonance"]["trigger"])
    valid_card = cast(dict[str, list[dict[str, object]]], trigger["valid_card"])
    instants = copy.deepcopy(valid_card["filters"][0])
    instants["type_filters"] = ["Card"]
    return cast(card_store.Json, instants)


def test_targets_only_a_single_creature_you_control(
    phase: dict[str, card_store.Json],
) -> None:
    description = cast(
        str,
        cast(dict[str, card_store.Json], phase["leyline_of_resonance"]["trigger"])[
            "description"
        ],
    )
    build = Build(description=description)
    spell = cast(dict[str, object], leyline_instants(phase))
    spell["properties"] = [
        *cast(list[object], spell["properties"]),
        {"type": "InZone", "zone": "Stack"},
    ]
    assert filter_of(Node(spell, "spell"), build) == (
        "Filter::Targets { what: "
        "&Recipients::Permanents(Objects::All { zone: Zone::Battlefield, filter: "
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]) }), "
        "only: true }"
    )


def test_targets_only_needs_its_words(phase: dict[str, card_store.Json]) -> None:
    spell = cast(dict[str, object], leyline_instants(phase))
    spell["properties"] = [
        *cast(list[object], spell["properties"]),
        {"type": "InZone", "zone": "Stack"},
    ]
    build = Build(
        description="Whenever you cast an instant spell that targets a creature"
    )
    with pytest.raises(phase_draft.Unsupported) as raised:
        filter_of(Node(spell, "spell"), build)
    assert raised.value.node_kind == "properties:TargetsOnly"


def test_the_whole_leyline_trigger_stays_unsupported(
    phase: dict[str, card_store.Json],
) -> None:
    """Its spell filter is an `Or` of two typed filters, which this reader does not read."""
    card = phase["leyline_of_resonance"]
    with pytest.raises(phase_draft.Unsupported) as raised:
        drafted(card)
    assert raised.value.node_kind == "trigger:SpellCast"


def test_a_spell_that_targets_any_target_is_rejected(
    phase: dict[str, card_store.Json],
) -> None:
    card = copy.deepcopy(phase["gnarlback_rhino"])
    trigger = cast(dict[str, dict[str, list[dict[str, object]]]], card["trigger"])
    trigger["valid_card"]["properties"][0]["filter"] = {"type": "Any"}
    with pytest.raises(phase_draft.Unsupported) as raised:
        drafted(card)
    assert raised.value.node_kind == "properties:Targets"
