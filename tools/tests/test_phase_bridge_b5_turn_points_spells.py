"""A casting restriction belongs to the face even when it has no spell ability."""

import json
from pathlib import Path

import pytest

from vellum_tools import draft, phase_draft
from vellum_tools.phase_draft import card

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b5-turn-points-spells.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())
ATTACKERS = "Condition::During { turn: None, point: TurnPoint::Step(TurnStep::DeclareAttackers) }"
COMBAT = "Condition::During { turn: None, point: TurnPoint::Phase(TurnPhase::Combat) }"
BEFORE = "Condition::During { turn: None, point: TurnPoint::BeforeStep(TurnStep::DeclareBlockers) }"
OTHER = "Condition::Compare(Amount::SpellsCast(Players::You), Comparison::AtLeast, Amount::Fixed(1))"


def read(name: str, value: object = None) -> str:
    entry = CARDS[name]
    build = phase_draft.Build(oracle_lines=str(entry["oracle_text"]).splitlines())
    card.casting_restrictions(
        entry["casting_restrictions"] if value is None else value, build
    )
    assert build.cast_condition is not None
    return build.cast_condition[1]


def test_a_creature_with_only_a_cast_condition_is_complete() -> None:
    name = "Hewed Stone Retainers"
    entry = CARDS[name]
    record: dict[str, object] = {
        "name": name,
        "layout": "normal",
        "faces": [
            {
                "name": name,
                "type_line": "Artifact Creature — Golem",
                "oracle_text": entry["oracle_text"],
            }
        ],
    }
    proposal = draft.compose(record, entry, tuple)
    assert proposal.complete
    assert (
        proposal.expression
        == f"Printed::HewedStoneRetainers.cast_only_if(&{OTHER}).card()"
    )


@pytest.mark.parametrize(
    ("name", "expected"),
    [
        (
            "Defiant Stand",
            f"Condition::All(&[{ATTACKERS}, Condition::BeenAttackedThisStep(Players::You)])",
        ),
        (
            "Would You Have Done the Same?",
            "Condition::Compare(Amount::Count(&permanents(Filter::All(&[Filter::Types(Types::CREATURE), yours()]))), Comparison::AtLeast, Amount::Fixed(1))",
        ),
        ("Teleport", ATTACKERS),
        ("Panic", f"Condition::All(&[{COMBAT}, {BEFORE}])"),
        ("Rapid Fire", BEFORE),
        ("Cauldron Dance", COMBAT),
        (
            "Festival",
            "Condition::During { turn: Some(Players::EachOpponent), point: TurnPoint::Step(TurnStep::Upkeep) }",
        ),
        (
            "Necrologia",
            "Condition::During { turn: Some(Players::You), point: TurnPoint::Step(TurnStep::End) }",
        ),
    ],
)
def test_every_restriction_is_required(name: str, expected: str) -> None:
    assert read(name) == expected


@pytest.mark.parametrize(
    "name",
    [
        "Grim Wanderer",
        "Berserk",
        "Glyph of Reincarnation",
        "Aleatory",
        "Berserker's Frenzy",
        "Camouflage",
    ],
)
def test_unsupported_or_incomplete_restrictions_are_rejected(name: str) -> None:
    with pytest.raises(phase_draft.Unsupported):
        read(name)


def test_only_one_other_spell_and_no_extra_fields() -> None:
    for fields in ({"count": 2}, {"count": True}, {"count": 1, "color": "Green"}):
        condition = {"type": "YouCastSpellCountAtLeast", **fields}
        with pytest.raises(phase_draft.Unsupported):
            read(
                "Hewed Stone Retainers",
                [{"type": "RequiresCondition", "data": {"condition": condition}}],
            )
    with pytest.raises(phase_draft.Unsupported):
        read("Teleport", CARDS["Hewed Stone Retainers"]["casting_restrictions"])
