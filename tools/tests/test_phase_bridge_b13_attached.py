"""The readers of what an Aura or Equipment does to its host (`bridge/b13_attached.py`),
fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import Build, Unsupported
from vellum_tools.phase_draft.bridge import b13_attached

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-attached.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def entry_of(card: str) -> dict[str, object]:
    return copy.deepcopy(CARDS[card])


def build_of(entry: dict[str, object]) -> Build:
    return Build(
        oracle_lines=str(entry["oracle_text"]).split("\n"),
        card_type=entry["card_type"],
    )


def nodes(entry: dict[str, object], field: str) -> list[dict[str, object]]:
    value = entry[field]
    assert isinstance(value, list)
    return value


def static(card: str, index: int = 0) -> str:
    entry = entry_of(card)
    node = nodes(entry, "static_abilities")[index]
    return phase_draft.statics.static(node, build_of(entry)).expression()


def layer(objects: str, condition: str, parts: str) -> str:
    return (
        "Ability::static_ability(&LayerSpec { "
        f"affected: {objects}, condition: {condition}, modifications: &[{parts}] }})"
    )


def test_a_host_quality_is_a_condition() -> None:
    assert static("edge of the divinity") == layer(
        "Objects::AttachedTo",
        "Some(Condition::Is(Objects::AttachedTo, Filter::Colors(Colors::WHITE)))",
        "Modification::ModifyPt(1, 2)",
    )


def test_the_type_an_equipment_attaches_to_is_no_condition() -> None:
    assert static("champion's helm") == layer(
        "Objects::AttachedTo", "None", "Modification::ModifyPt(2, 2)"
    )


def test_control_of_the_enchanted_permanent() -> None:
    assert static("lay claim") == layer(
        "Objects::AttachedTo", "None", "Modification::Control"
    )


def bans(card: str) -> list[str]:
    entry = entry_of(card)
    read = [
        phase_draft.Node(node, "static") for node in nodes(entry, "static_abilities")
    ]
    found = b13_attached.paired_bans(read, build_of(entry))
    assert found is not None
    return [ability.expression() for ability in found[1]]


ATTACK_OR_BLOCK = (
    "Ability::rule_change(&RuleChange { players: Players::You, "
    "what: Governed::AttackOrBlock(Objects::AttachedTo), when: When::Never })"
)


def test_two_bans_of_one_sentence_are_one_rule() -> None:
    assert bans("cage of hands") == [ATTACK_OR_BLOCK]


def test_an_activation_ban_shares_the_paragraph() -> None:
    assert bans("secure detention") == [
        ATTACK_OR_BLOCK,
        "Ability::rule_change(&RuleChange { players: Players::EachPlayer, "
        "what: Governed::ActivateAbilities { sources: AbilitySources::AttachedTo, "
        "mana_abilities: true }, when: When::Never }).in_paragraph_before()",
    ]


def test_a_pump_of_the_host_is_not_a_mass_pump() -> None:
    entry = entry_of("blessing")
    node = nodes(entry, "abilities")[0]
    drafted = phase_draft.ability(node, build_of(entry)).expression()
    assert "Objects::AttachedTo" in drafted


def test_a_ban_on_more_than_attacking_and_blocking_is_refused() -> None:
    with pytest.raises(Unsupported):
        static("bound in gold")
