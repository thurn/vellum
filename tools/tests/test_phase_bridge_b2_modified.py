"""Modified, multicolored, "with a counter", "enchanted by an Aura you control" and "as long
as this creature is equipped", read from real Phase filters and conditions."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, phase_draft
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Node
from vellum_tools.phase_draft.registry import CONDITIONS, PROPERTIES
from vellum_tools.phase_draft.targets import filter_of

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b2_modified.json"


@pytest.fixture
def phase() -> dict[str, dict[str, card_store.Json]]:
    return cast(dict[str, dict[str, card_store.Json]], json.loads(FIXTURE.read_text()))


def read_filter(value: card_store.Json) -> str:
    return filter_of(Node(copy.deepcopy(value), "filter"), Build())


def test_kodama_reads_modified_creatures_you_control(
    phase: dict[str, dict[str, card_store.Json]],
) -> None:
    assert read_filter(phase["kodama_of_the_west_tree"]["affected"]) == (
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), "
        "Filter::Modified])"
    )


def test_ambitious_assault_counts_modified_creatures_you_control(
    phase: dict[str, dict[str, card_store.Json]],
) -> None:
    assert read_filter(phase["ambitious_assault"]["filter"]) == (
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), "
        "Filter::Modified])"
    )


def test_glass_reads_multicolored_creatures_you_control(
    phase: dict[str, dict[str, card_store.Json]],
) -> None:
    assert read_filter(phase["glass_of_the_guildpact"]["affected"]) == (
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), "
        "Filter::Multicolored])"
    )


def test_nils_reads_creatures_with_any_counter(
    phase: dict[str, dict[str, card_store.Json]],
) -> None:
    assert read_filter(phase["nils_discipline_enforcer"]["affected"]) == (
        "Filter::All(&[Filter::Types(Types::CREATURE), with_any_counter()])"
    )


def test_killian_reads_enchanted_by_an_aura_you_control(
    phase: dict[str, dict[str, card_store.Json]],
) -> None:
    assert read_filter(phase["killian_decisive_mentor"]["valid_card"]) == (
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Enchanted { ours: true }])"
    )


def test_an_attachment_of_another_kind_is_rejected(
    phase: dict[str, dict[str, card_store.Json]],
) -> None:
    valid_card = copy.deepcopy(phase["killian_decisive_mentor"]["valid_card"])
    assert isinstance(valid_card, dict)
    properties = cast(list[dict[str, object]], valid_card["properties"])
    properties[0]["kind"] = "Equipment"
    with pytest.raises(phase_draft.Unsupported) as raised:
        read_filter(valid_card)
    assert raised.value.node_kind == "HasAttachment:Equipment:You"


def test_armory_veteran_reads_as_long_as_it_is_equipped(
    phase: dict[str, dict[str, card_store.Json]],
) -> None:
    condition = phase["armory_veteran"]["condition"]
    assert isinstance(condition, dict)
    reader = CONDITIONS.reader(condition["type"])
    assert reader(Node({}, "condition"), Build()) == (
        "Condition::Is(Objects::This, Filter::Equipped)"
    )


def test_equipped_by_is_not_read_as_equipped(
    phase: dict[str, dict[str, card_store.Json]],
) -> None:
    """Leonin Scimitar's "Equipped creature" is the creature it is attached to."""
    assert "EquippedBy" not in PROPERTIES
    with pytest.raises(phase_draft.Unsupported):
        read_filter(phase["leonin_scimitar"]["affected"])
