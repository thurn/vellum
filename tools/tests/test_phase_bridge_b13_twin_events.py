"""One printed trigger with several events (`bridge/b13_twin_events.py`), fed Phase's own
JSON for each card."""

import copy
import json
import re
from pathlib import Path
from typing import cast

from vellum_tools import draft

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-twin-events.json"
CARDS: dict[str, dict[str, draft.Json]] = json.loads(FIXTURE.read_text())


def drafted(card: str, find: str = "", replace: str = "") -> draft.Draft:
    """The card's draft, with `find` replaced in the Oracle text of the card and of
    Phase's entry, but not in the description of any trigger."""
    record = copy.deepcopy(CARDS[card]["record"])
    entry = copy.deepcopy(CARDS[card]["phase"])
    face = cast(list[draft.Json], record["faces"])[0]
    if find:
        face["oracle_text"] = str(face["oracle_text"]).replace(find, replace)
        entry["oracle_text"] = str(entry["oracle_text"]).replace(find, replace)
    return draft.compose(record, entry, lambda: (), audit=False)


def test_two_events_share_one_effect_and_one_paragraph() -> None:
    result = drafted("Patron of the Arts")
    assert not result.unresolved
    assert "static JOINED_EFFECT_0: Effect = " in result.preamble
    assert result.expression.startswith(
        "Printed::PatronOfTheArts.abilities(&[\n"
        "    when_enters(&JOINED_EFFECT_0),\n"
        "    Ability::triggered(&Trigger::DIES).effect(&JOINED_EFFECT_0)"
        ".in_paragraph_before(),\n"
        "]).card().creating(&[&TREASURE])"
    )


def test_the_abilities_share_a_target() -> None:
    result = drafted("Hunting Moa")
    assert not result.unresolved
    assert (
        "    Ability::triggered(&Trigger::ENTERS).target(&TargetSpec::creature())"
        ".effect(&JOINED_EFFECT_0),\n"
        "    Ability::triggered(&Trigger::DIES).target(&TargetSpec::creature())"
        ".effect(&JOINED_EFFECT_0).in_paragraph_before(),\n"
    ) in result.expression


def test_a_step_is_an_event_too() -> None:
    result = drafted("Crack in Time")
    assert not result.unresolved
    assert "Trigger::step(TurnStep::PrecombatMain, Players::You)" in result.expression


def test_a_spell_or_ability_of_an_opponent_is_an_event_too() -> None:
    result = drafted("Shield Mare")
    assert not result.unresolved
    assert "BecomesTargetOfSpellOrAbility" in result.expression


def test_events_the_card_does_not_name_are_not_joined() -> None:
    # The card says "or is put into exile", and Phase's trigger says "or dies".
    result = drafted("Goblin Marshal", "enters or dies", "enters or is put into exile")
    assert [clause.reason for clause in result.unresolved] == [
        "Translated ability text differs"
    ]


def test_an_event_with_its_own_condition_is_refused() -> None:
    result = drafted("Pelt Collector")
    assert "JoinedTrigger.condition" in [c.node_kind for c in result.unresolved]


def test_the_second_event_keeps_the_const_its_trigger_head_was_moved_into() -> None:
    result = drafted("Staff of the Sun Magus")
    assert not result.unresolved
    found = re.search(r"const (\w+): Trigger = ", result.preamble)
    assert found
    assert f"Ability::triggered(&{found[1]})" in result.expression


def test_a_shared_effect_names_the_reflexive_ability_after_both_events() -> None:
    result = drafted("Quantum Entanglement")
    assert not result.unresolved
    assert "reflexive(Condition::Did, 2)]);" in result.preamble
