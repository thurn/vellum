"""Activation limits, triggers on one player's turns and "can't cast" for a turn
(`bridge/b14_activator.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-activator.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(copy.deepcopy(entry), oracle, context, set())


def refusals(entry: Json) -> list[str]:
    return [clause.node_kind or clause.reason for clause in candidates(entry).rejected]


def drafted(entry: Json) -> str:
    found = candidates(entry).abilities
    return "\n".join(" ".join((a.ability.builder, *a.ability.effects)) for a in found)


def silenced(players: str) -> str:
    return (
        f"change_rule(&RuleChange {{ players: {players}, "
        "what: Governed::CastSpells(Filter::Any), when: When::Never }, "
        "Duration::EndOfTurn)"
    )


@pytest.mark.parametrize(
    ("card", "expression"),
    (
        ("mild-mannered librarian", ".activate_only_once()"),
        (
            "gravestone strider",
            'Ability::mana(Cost::mana(mana("{1}")), ManaSet::any_color(1))'
            ".once_each_turn()",
        ),
        ("chromatic sphere", "draw(you(), 1)])).as_an_instant()"),
        ("silence", silenced("Players::EachOpponent")),
        ("xantid swarm", silenced("Players::DefendingPlayer")),
        (
            "arena trickster",
            "numbered(CastNumber::ByCaster(1)))"
            ".triggers_while(&Condition::TurnOf(Players::EachOpponent))",
        ),
        (
            "glademuse",
            ".only_if(&Condition::Not(&Condition::TurnOf(Players::ThatPlayer)))",
        ),
        ("jeering instigator", ".only_if(&Condition::TurnOf(Players::You))"),
    ),
)
def test_activator_readers_say_the_vocabulary(card: str, expression: str) -> None:
    assert expression in drafted(CARDS[card])


@pytest.mark.parametrize(
    ("card", "kind"),
    (
        ("pit imp", "restriction:MaxTimesEachTurn"),
        ("abeyance", "restriction.activity.spell_filter"),
    ),
)
def test_a_shape_without_vocabulary_is_refused(card: str, kind: str) -> None:
    assert kind in refusals(CARDS[card])


@pytest.mark.parametrize(
    ("card", "field", "found"),
    (
        ("mild-mannered librarian", "abilities", "OnlyOnce"),
        ("silence", "abilities", "OpponentsOfSourceController"),
        ("arena trickster", "triggers", "Opponent"),
    ),
)
def test_an_unknown_kind_is_refused(card: str, field: str, found: str) -> None:
    text = json.dumps(CARDS[card][field])
    assert f'"{found}"' in text
    changed = json.loads(text.replace(f'"{found}"', '"NoSuchKind"'))
    assert refusals({**CARDS[card], field: changed})
