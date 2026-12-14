"""The reader of copy effects with a duration (`bridge/b3_durations_copy.py`), fed Phase's
own JSON for Shapesharer, Mirrorweave, Mizzium Transreliquat and Cytoshape."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import Build, Unsupported, compose
from vellum_tools.phase_draft.registry import DURATIONS

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b3_durations_copy.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def card(name: str) -> tuple[dict[str, object], Build]:
    """The card's Phase entry and a build with its Oracle lines."""
    entry = CARDS[name]
    build = Build()
    build.oracle_lines = str(entry["oracle_text"]).split("\n")
    return entry, build


def ability_node(entry: dict[str, object], index: int = 0) -> dict[str, object]:
    nodes = entry["abilities"]
    assert isinstance(nodes, list)
    found = copy.deepcopy(nodes[index])
    assert isinstance(found, dict)
    return found


def test_until_your_next_turn_reads_as_its_duration() -> None:
    reader = DURATIONS.reader("UntilYourNextTurn")
    assert reader("UntilYourNextTurn", Build()) == "Duration::UntilYourNextTurn"


def test_shapesharer_copies_target_creature_until_your_next_turn() -> None:
    entry, build = card("shapesharer")
    drafted = compose.ability(ability_node(entry), build)
    assert drafted.effects == (
        "become_copy(nth_target(0), nth_target(1), Duration::UntilYourNextTurn)",
    )
    assert drafted.targets == (
        "TargetSpec::one(TargetKind::Permanent, Filter::Subtype(Subtype::Shapeshifter))",
        "TargetSpec::creature()",
    )


def test_mirrorweave_copies_target_nonlegendary_creature_until_end_of_turn() -> None:
    entry, build = card("mirrorweave")
    drafted = compose.ability(ability_node(entry), build)
    assert drafted.builder == "Ability::spell()"
    assert drafted.effects == (
        "become_copy(Objects::Other(&Objects::All { zone: Zone::Battlefield, "
        "filter: Filter::Types(Types::CREATURE) }), target(), Duration::EndOfTurn)",
    )
    assert drafted.targets == (
        "TargetSpec::one(TargetKind::Permanent, Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY))]))",
    )


def test_mizzium_transreliquat_temporary_copy_reads_and_permanent_copy_is_rejected() -> (
    None
):
    entry, build = card("mizzium transreliquat")
    drafted = compose.ability(ability_node(entry, 0), build)
    assert drafted.effects == ("become_copy(this(), target(), Duration::EndOfTurn)",)
    assert drafted.targets == (
        "TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))",
    )
    with pytest.raises(Unsupported) as raised:
        compose.ability(ability_node(entry, 1), build)
    assert raised.value.node_kind == "effect:BecomeCopy"


def test_cytoshape_choose_form_is_rejected() -> None:
    entry, build = card("cytoshape")
    with pytest.raises(Unsupported):
        compose.ability(ability_node(entry), build)
