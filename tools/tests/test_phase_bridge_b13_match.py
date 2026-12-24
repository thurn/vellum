"""Clauses whose words Phase changes slightly (`clause_text`)."""

import copy
import json
from pathlib import Path
from typing import Any

import pytest

from vellum_tools import clause_text, draft

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-match.json"
CARDS: dict[str, Any] = json.loads(FIXTURE.read_text())


def proposal(name: str, oracle: str | None = None, phase: Any = None) -> draft.Draft:
    record = copy.deepcopy(CARDS[name]["record"])
    entry = copy.deepcopy(phase if phase is not None else CARDS[name]["phase"])
    if oracle is not None:
        record["faces"][0]["oracle_text"] = oracle
        entry["oracle_text"] = oracle
    return draft.compose(record, entry, tuple)


def test_a_missing_other_is_proved_by_the_nodes_property() -> None:
    drafted = proposal("Gallows Warden")
    assert drafted.complete
    assert (
        "Ability::static_ability(&LayerSpec { affected: Objects::Other(&permanents("
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), "
        "Filter::Subtype(Subtype::Spirit)]))), condition: None, "
        "modifications: &[Modification::ModifyPt(0, 1)] })"
    ) in drafted.expression


def test_other_without_the_property_is_refused() -> None:
    entry = copy.deepcopy(CARDS["Gallows Warden"]["phase"])
    entry["static_abilities"][0]["affected"]["properties"] = []
    assert not proposal("Gallows Warden", phase=entry).complete


def test_the_property_without_other_is_refused() -> None:
    oracle = CARDS["Gallows Warden"]["record"]["faces"][0]["oracle_text"]
    drafted = proposal("Gallows Warden", oracle.replace("Other Spirit", "Spirit"))
    assert not drafted.complete


def test_a_spell_keeps_its_cant_be_countered_beside_its_effect() -> None:
    drafted = proposal("Long Goodbye")
    assert drafted.complete
    rule = (
        "Ability::rule_change(&RuleChange { players: Players::EachPlayer, "
        "what: Governed::Counter(Objects::This), when: When::Never })"
    )
    assert rule in drafted.expression
    assert drafted.expression.index(rule) < drafted.expression.index("Ability::spell()")


def test_the_ring_and_a_short_name_pair_with_phases_words() -> None:
    assert proposal("Fiery Inscription").complete
    assert proposal("Mirri the Cursed").complete


def test_a_word_that_is_not_the_cards_name_is_not_its_short_name() -> None:
    oracle = CARDS["Mirri the Cursed"]["record"]["faces"][0]["oracle_text"]
    drafted = proposal(
        "Mirri the Cursed", oracle.replace("Whenever Mirri", "Whenever Zombie")
    )
    assert not drafted.complete


def test_the_added_instant_timing_leaves_the_real_blocker() -> None:
    reasons = [clause.reason for clause in proposal("Chromatic Sphere").unresolved]
    assert reasons == ["ability.sub_ability: unsupported on a mana ability"]


@pytest.mark.parametrize(
    ("oracle", "phase"),
    [
        ("you get {E} {E}.", "you get {E} {E} ."),
        (
            'create a token with "this token can\'t block."',
            'create a token with "~ can\'t block."',
        ),
        (
            "whenever Lieutenant Sulu attacks, it explores.",
            "whenever ~ attacks, it explores.",
        ),
    ],
)
def test_one_spelling(oracle: str, phase: str) -> None:
    assert clause_text.same(oracle, phase, "Lieutenant Hikaru Sulu", False)


def test_this_token_outside_quotes_is_not_the_card() -> None:
    assert not clause_text.same("this token can't block.", "~ can't block.", "A", False)
