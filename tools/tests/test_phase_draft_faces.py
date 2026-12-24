"""Cards of several faces are drafted face by face from Phase's entry for each face."""

import json
from pathlib import Path
from typing import cast

from vellum_tools import card_store, draft, draft_faces

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-draft-faces.json"
PHASE: dict[str, card_store.Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def record(layout: str, *faces: tuple[str, str]) -> card_store.Json:
    """A store record of `faces`, each a (type line, Oracle text) pair under the name that
    Phase's entry for it has."""
    named = [
        (str(PHASE[key]["name"]), type_line, str(PHASE[key]["oracle_text"]))
        for key, type_line in faces
    ]
    return {
        "name": " // ".join(name for name, _, _ in named),
        "layout": layout,
        "faces": [
            {"name": name, "type_line": type_line, "oracle_text": text}
            for name, type_line, text in named
        ],
    }


def test_a_split_card_has_one_printed_face_for_each_half() -> None:
    fire_ice = record("split", ("fire", "Instant"), ("ice", "Instant"))
    proposal = draft_faces.compose(fire_ice, PHASE, tuple)
    assert proposal.complete
    assert proposal.preamble == ""
    assert proposal.expression == (
        "card_with_shape(\n"
        "    Card::FireIce,\n"
        "    PrintedShape::Fire,\n"
        "    &[\n"
        "        Printed::Fire.abilities(&[\n"
        "    Ability::spell().target(&TargetSpec::any_target().range(1, 2))"
        ".effect(&deal_divided(2)),\n"
        "]),\n"
        "        Printed::Ice.abilities(&[\n"
        "    Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))"
        ".effect(&sequence(&[Effect::Tap(target()), draw(you(), 1)])),\n"
        "]),\n"
        "    ],\n"
        ")"
    )


def bonecrusher() -> card_store.Json:
    return record(
        "adventure",
        ("bonecrusher giant", "Creature — Giant"),
        ("stomp", "Instant — Adventure"),
    )


def test_an_adventure_is_blocked_by_the_node_kind_of_its_creature_face() -> None:
    proposal = draft_faces.compose(bonecrusher(), PHASE, tuple)
    assert not proposal.complete
    assert proposal.expression == ""
    assert [c.node_kind for c in proposal.unresolved] == [
        "target:TriggeringSpellController"
    ]


def test_the_adventure_face_is_drafted_from_its_own_entry() -> None:
    stomp = draft.compose_face(bonecrusher(), 1, PHASE["stomp"], tuple)
    assert stomp.unresolved == ()
    assert stomp.expression == (
        "Printed::Stomp.abilities(&[\n"
        "    Ability::spell().target(&TargetSpec::any_target()).effect(&sequence(&["
        "change_rule(&RuleChange { players: Players::EachPlayer, "
        "what: Governed::PreventDamage { combat_only: false }, when: When::Never }, Duration::EndOfTurn), "
        "deal_damage_to_any_target(2)])),\n"
        "])"
    )


def test_a_transform_card_whose_back_face_phase_lacks_is_rejected() -> None:
    mariner = record("transform", ("hookhand mariner", "Creature — Human Werewolf"))
    faces = cast(list[card_store.Json], mariner["faces"])
    back = {
        "name": "Riphook Raider",
        "type_line": "Creature — Werewolf",
        "oracle_text": "This creature can't be blocked by creatures with power 2 or "
        "less.\nNightbound",
    }
    mariner = {**mariner, "name": "Hookhand Mariner // Riphook Raider"}
    mariner["faces"] = [*faces, back]
    proposal = draft_faces.compose(mariner, PHASE, tuple)
    assert not proposal.complete
    assert proposal.expression == ""
    assert [(c.text, c.node_kind) for c in proposal.unresolved] == [
        ("Riphook Raider", "layout:transform.face")
    ]


def test_a_face_whose_entry_has_another_layout_is_rejected() -> None:
    fire_ice = record("split", ("fire", "Instant"), ("ice", "Instant"))
    phase = {**PHASE, "ice": {**PHASE["ice"], "layout": None}}
    proposal = draft_faces.compose(fire_ice, phase, tuple)
    assert [c.node_kind for c in proposal.unresolved] == ["layout:split.face"]


def test_a_siege_is_rejected_until_its_intrinsic_ability_is_written() -> None:
    siege = record("transform", ("fire", "Battle — Siege"), ("ice", "Creature"))
    proposal = draft_faces.compose(siege, PHASE, tuple)
    assert not proposal.complete
    assert [c.node_kind for c in proposal.unresolved] == ["layout:Siege"]


def test_a_fuse_card_is_rejected_but_its_unfused_neighbour_is_not() -> None:
    fused = record("split", ("fire", "Instant"), ("ice", "Instant"))
    fused["faces"][1]["oracle_text"] += "\nFuse (You may cast both halves.)"  # type: ignore[index]
    assert [
        c.node_kind for c in draft_faces.compose(fused, PHASE, tuple).unresolved
    ] == ["layout:fuse"]
    plain = record("split", ("fire", "Instant"), ("ice", "Instant"))
    assert draft_faces.compose(plain, PHASE, tuple).complete
