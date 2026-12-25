"""Copies of permanents and spells, read from real Phase JSON."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff
from vellum_tools.phase_draft.bridge import b13_copies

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
        # The creature has left the battlefield, so an engine copy would do nothing.
        ("absorb identity", "effect:BecomeCopy"),
    ),
)
def test_an_unsupported_copy_is_refused(card: str, reason: str) -> None:
    assert reason in reasons(candidates(card))


def test_an_unknown_copy_change_is_refused() -> None:
    text = json.dumps(CARDS["urza, prince of kroog"])
    entry: Json = json.loads(text.replace('"AddType"', '"NoSuchKind"'))
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    drafted = draft.phase_candidates(entry, oracle, context, set(), lambda: [], name)
    assert "replacement.execute.effect.additional_modifications:NoSuchKind" in (
        reasons(drafted)
    )


def test_a_color_exception_names_its_type_by_path() -> None:
    # The Scarab God: "except it's a 4/4 black Zombie". The prelude has no `ColorWords`,
    # and a `use` line beside the full path is an unused import.
    build = candidates("reiterate").build
    b13_copies.exception([{"type": "SetColor", "colors": ["Black"]}], build)
    assert "vellum_card::ColorWords::new(" in build.excepts[-1]
    assert not any("ColorWords" in line for line in build.uses)
