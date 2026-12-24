"""Copies of permanents and spells, read from real Phase JSON."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-copies.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(card: str) -> draft.PhaseCandidates:
    entry = CARDS[card]
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], card == "reiterate")
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(entry, oracle, context, set(), lambda: [], name)


def reasons(drafted: draft.PhaseCandidates) -> list[str]:
    return [clause.node_kind or clause.reason for clause in drafted.rejected]


@pytest.mark.parametrize(
    ("card", "effect", "exceptions"),
    (
        ("reiterate", "copy_spell(target())", []),
        ("strionic resonator", "copy_spell(target())", []),
        (
            "miirym, sentinel wyrm",
            "create_copy_except(you(), that_card(), ExceptIx::new(0))",
            [
                "CopyException(&[CopyChange::WithoutSupertypes("
                "Supertypes::LEGENDARY)])"
            ],
        ),
        (
            "impossible man",
            "Effect::BecomeCopy { objects: this(), of: target(), "
            "except: Some(ExceptIx::new(0)), duration: Duration::EndOfTurn }",
            ['CopyException(&[CopyChange::Name("Impossible Man")])'],
        ),
    ),
)
def test_copy(card: str, effect: str, exceptions: list[str]) -> None:
    drafted = candidates(card)
    assert reasons(drafted) == []
    assert drafted.abilities[-1].ability.effects == (effect,)
    assert drafted.build.excepts == exceptions


@pytest.mark.parametrize(
    ("card", "reason"),
    (
        (
            "urza, prince of kroog",
            "replacement.execute.effect.additional_modifications:AddType",
        ),
        # The creature has left the battlefield, so an engine copy would do nothing.
        ("absorb identity", "effect:BecomeCopy"),
    ),
)
def test_an_unsupported_copy_is_refused(card: str, reason: str) -> None:
    assert reason in reasons(candidates(card))
