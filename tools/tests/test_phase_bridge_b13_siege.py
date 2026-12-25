"""Siege battles and split cards with fuse (`bridge/b13_siege.py`), fed Phase's own JSON
for each face."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import draft_faces
from vellum_tools.phase_draft import Ability, Build, Unsupported
from vellum_tools.phase_draft.bridge import b13_siege
from vellum_tools.phase_draft.node import Json

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-siege.json"
DATA: dict[str, dict[str, Json]] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def test_a_siege_lists_its_intrinsic_ability_first_on_its_front_face() -> None:
    record = DATA["records"]["Invasion of Dominaria // Serra Faithkeeper"]
    proposal = draft_faces.compose(record, DATA["phase"], tuple)
    assert proposal.unresolved == ()
    assert proposal.expression == (
        "card_with_shape(\n"
        "    Card::InvasionOfDominaria,\n"
        "    PrintedShape::InvasionOfDominaria,\n"
        "    &[\n"
        "        Printed::InvasionOfDominaria.abilities(&[\n"
        "    Ability::siege(),\n"
        "    when_enters(&sequence(&[gain_life(you(), 4), draw(you(), 1)]))"
        ",\n"
        "]).wordings(&[Wording::of(1).joined(&[Join::And])]),\n"
        "        Printed::SerraFaithkeeper.keywords("
        "Keywords::FLYING.union(Keywords::VIGILANCE)),\n"
        "    ],\n"
        ")"
    )


FAR = (
    "Printed::Far.abilities(&[\n"
    "    Ability::spell().target(&TargetSpec::creature())"
    ".effect(&return_to_hand(target())),\n"
    "]).wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])"
)
AWAY = (
    "Printed::Away.abilities(&[\n"
    "    Ability::spell().target(&TargetSpec::player())"
    ".effect(&sacrifice_chosen(target_player(), "
    "Filter::Types(Types::CREATURE), 1)),\n"
    "])"
)


def test_a_fuse_card_has_a_fused_face_with_both_halves_targets_in_order() -> None:
    record = DATA["records"]["Far // Away"]
    proposal = draft_faces.compose(record, DATA["phase"], tuple)
    assert proposal.unresolved == ()
    assert proposal.expression == (
        "card_with_shape(\n"
        "    Card::FarAway,\n"
        "    PrintedShape::Far,\n"
        "    &[\n"
        f"        {FAR},\n"
        f"        {AWAY},\n"
        f"        Face::fused(Card::FarAway, &{FAR}, &{AWAY}, &[\n"
        "    Ability::spell().targeting(&[TargetSpec::creature(), "
        "TargetSpec::player()]).effect(&sequence(&[return_to_hand(target()), "
        "sacrifice_chosen(nth_target_player(1), "
        "Filter::Types(Types::CREATURE), 1)])),\n"
        "]),\n"
        "    ],\n"
        ")"
    )
    assert "CastingOption::Fuse" not in proposal.expression


def half(ability: Ability) -> b13_siege.Half:
    return b13_siege.Half("Turn", "", (ability,), Build())


def test_a_half_that_is_not_one_spell_ability_cannot_be_fused() -> None:
    modal = half(Ability("Ability::modal(&MODES)"))
    plain = half(Ability("Ability::spell()", ("draw(you(), 1)",)))
    with pytest.raises(Unsupported) as raised:
        b13_siege.fused("Card::Turn", modal, plain)
    assert raised.value.node_kind == "layout:fuse.not_one_spell_ability"


def test_a_battle_that_is_no_siege_gains_no_ability() -> None:
    face = cast(Json, {"type_line": "Battle"})
    assert b13_siege.finish(face, [], Build()) == []
