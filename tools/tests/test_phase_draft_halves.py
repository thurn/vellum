"""Static abilities Phase splits out of one sentence, and the order a card says one
effect's parts in, from real cards' Phase JSON."""

import copy
import json
import re
from pathlib import Path
from typing import Any

from vellum_tools import draft_twins, paths, phase_draft
from vellum_tools.draft_reading import Reading
from vellum_tools.phase_draft.oracle_order import DECLARED

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-draft-halves.json"
CARDS: dict[str, list[dict[str, Any]]] = json.loads(FIXTURE.read_text())


def read(entries: list[dict[str, Any]]) -> Reading:
    reading = Reading(phase_draft.Build())
    listed: list[object] = [*entries]
    for indexes in draft_twins.shared_sentences(reading, listed, set()).values():
        if indexes:
            draft_twins.attempt(reading, [listed[i] for i in indexes])
    return reading


def test_both_halves_of_a_sentence_are_one_candidate() -> None:
    [candidate] = read(CARDS["Aether Tunnel"]).abilities
    assert candidate.ability.expression() == (
        "Ability::static_ability(&LayerSpec { affected: Objects::AttachedTo, "
        "condition: None, modifications: &[Modification::ModifyPt(1, 0)] })"
    )
    assert [half.expression() for half in candidate.following] == [
        "Ability::rule_change(&RuleChange { players: Players::You, "
        "what: Governed::BeBlocked(Objects::AttachedTo), when: When::AsUsual })"
        ".in_paragraph_before()"
    ]


def test_an_unread_half_rejects_the_whole_sentence() -> None:
    entries = copy.deepcopy(CARDS["Aether Tunnel"])
    entries[1]["mode"] = "NoSuchKind"
    reading = read(entries)
    assert reading.abilities == []
    assert [clause.node_kind for clause in reading.rejected] == ["static:NoSuchKind"]


def test_the_enchanted_creature_attacks_each_combat() -> None:
    [candidate] = read(CARDS["Furor of the Bitten"]).abilities
    assert [half.expression() for half in candidate.following] == [
        "Ability::rule_change(&RuleChange { players: Players::You, "
        "what: Governed::MustAttack(Objects::AttachedTo), when: When::AsUsual })"
        ".in_paragraph_before()"
    ]


def modifications(name: str) -> str:
    return phase_draft.statics.static(
        copy.deepcopy(CARDS[name][0]), phase_draft.Build()
    ).expression()


def test_a_keyword_said_before_a_quoted_ability_comes_first() -> None:
    assert (
        "modifications: &[Modification::AddKeywords(Keywords::HASTE), "
        "Modification::grant(0)]" in modifications("Lightning Prowess")
    )


def test_keywords_keep_the_order_of_the_card() -> None:
    assert (
        "Modification::AddKeywords(Keywords::FIRST_STRIKE), "
        "Modification::AddKeywords(Keywords::TRAMPLE), "
        "Modification::AddKeywords(Keywords::HASTE)"
        in modifications("Chariot of Victory")
    )


def test_the_keyword_order_is_that_of_the_source() -> None:
    source = paths.REPO / "engine/crates/vellum_card/src/characteristics.rs"
    block = source.read_text(encoding="utf-8").split("Keywords(u64) {")[1]
    block = block.split("\n    }\n")[0]
    assert DECLARED == tuple(
        re.findall(r"^\s+([A-Z][A-Z_]*) = \d+,", block, re.MULTILINE)
    )


def test_a_mode_that_only_repeats_a_half_adds_nothing() -> None:
    [opponents] = read(CARDS["Archetype of Finality"]).abilities
    assert opponents.following == ()
    assert "CantHaveKeywords(Keywords::DEATHTOUCH)" in opponents.ability.builder
