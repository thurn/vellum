"""Paired Phase triggers with one shared Rust effect and one printed paragraph."""

import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import triggers
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Json, Unsupported

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b4_paired_triggers.json"
)
NODES: dict[str, Json] = json.loads(FIXTURE.read_text())


def read(name: str, build: Build) -> list[str]:
    return [ability.expression() for ability in triggers.abilities(NODES[name], build)]


def test_sentinel_enters_or_attacks_with_one_map_effect() -> None:
    build = Build()
    assert read("Sentinel of the Nameless City", build) == [
        "when_enters(&PAIRED_EFFECT_0)",
        "whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before()",
    ]
    assert build.statics == [
        "static PAIRED_EFFECT_0: Effect = create_tokens(you(), &MAP, 1);"
    ]
    assert build.creating == ["&MAP"]
    assert build.uses == {"use crate::tokens::MAP;"}


def test_dusk_urchins_attacks_or_blocks_with_one_counter_effect() -> None:
    build = Build()
    assert read("Dusk Urchins", build) == [
        "whenever_attacks(&PAIRED_EFFECT_0)",
        "Ability::triggered(&Trigger::BLOCKS).effect(&PAIRED_EFFECT_0).in_paragraph_before()",
    ]
    assert build.statics == [
        "static PAIRED_EFFECT_0: Effect = add_counters(this(), CounterKind::MinusOne, 1);"
    ]


def test_both_triggers_use_the_same_target_spec() -> None:
    build = Build()
    spec = (
        "TargetSpec::one(TargetKind::Permanent, "
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]))"
    )
    assert read("Haliya, Ascendant Cadet", build) == [
        f"Ability::triggered(&Trigger::ENTERS).target(&{spec}).effect(&PAIRED_EFFECT_0)",
        f"Ability::triggered(&Trigger::ATTACKS).target(&{spec})"
        ".effect(&PAIRED_EFFECT_0).in_paragraph_before()",
    ]
    assert build.statics == [
        "static PAIRED_EFFECT_0: Effect = add_counters(target(), CounterKind::PlusOne, 1);"
    ]


def test_both_optional_triggers_share_one_may() -> None:
    build = Build()
    assert read("Dread Osseosaur", build) == [
        "when_enters(&PAIRED_EFFECT_0)",
        "whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before()",
    ]
    assert build.statics == [
        "static PAIRED_EFFECT_0: Effect = may(you(), &mill(you(), 2));"
    ]


def test_elder_gargaroths_modes_are_not_shared_by_a_paired_trigger() -> None:
    with pytest.raises(Unsupported) as error:
        read("Elder Gargaroth", Build())
    assert error.value.node_kind == "modal.trigger"


def test_two_abilities_cannot_share_one_limit() -> None:
    # The pinned parse has no constrained pair. Give Sentinel a real OncePerTurn constraint.
    trigger = dict(NODES["Sentinel of the Nameless City"])
    trigger["description"] = (
        "Whenever this creature enters or attacks, create a Map token. "
        "This ability triggers only once each turn."
    )
    trigger["constraint"] = NODES["Seedglaive Mentor constraint"]
    with pytest.raises(Unsupported) as error:
        triggers.abilities(trigger)
    assert error.value.node_kind == "EntersOrAttacks.constraint:OncePerTurn"


def test_an_intervening_if_prevents_the_paragraph_from_merging() -> None:
    with pytest.raises(Unsupported) as error:
        read("Bloodhall Priest", Build())
    assert error.value.node_kind == "EntersOrAttacks.condition"


@pytest.mark.parametrize(
    ("changed", "kind"),
    [
        ({"valid_card": None}, "EntersOrAttacks.valid_card"),
        ({"valid_card": {"type": "Typed"}}, "EntersOrAttacks.valid_card:Typed"),
        ({"trigger_zones": ["Graveyard"]}, "EntersOrAttacks.trigger_zones"),
    ],
)
def test_only_the_source_on_the_battlefield_can_use_the_pair(
    changed: Json, kind: str
) -> None:
    with pytest.raises(Unsupported) as error:
        triggers.abilities({**NODES["Sentinel of the Nameless City"], **changed})
    assert error.value.node_kind == kind
