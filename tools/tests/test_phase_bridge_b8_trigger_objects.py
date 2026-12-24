"""The `Drawn` and `TurnFaceUp` trigger readers, from real Phase JSON."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Target, Unsupported, targets
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import triggered

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b8-trigger-objects.json"
)


@pytest.fixture(scope="module")
def cards() -> dict[str, Json]:
    return cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))


def fixture_trigger(
    cards: dict[str, Json], name: str, index: int = 0
) -> tuple[Json, Build]:
    entry = cards[name]
    text = render_diff.strip_reminder_text(
        str(entry["oracle_text"]), render_diff.Context((str(entry["name"]),))
    )
    return cast(list[Json], entry["triggers"])[index], Build(
        oracle_lines=text.splitlines()
    )


def head(expression: str) -> str:
    return expression.split(".effect(", 1)[0].split(".target(", 1)[0]


@pytest.mark.parametrize(
    ("name", "index", "builder"),
    [
        (
            "bloodhaze wolverine",
            0,
            "Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })",
        ),
        (
            "a-queza, augur of agonies",
            0,
            "Ability::triggered(&const { Trigger::draws(Players::You) })",
        ),
        (
            "fate unraveler",
            0,
            "Ability::triggered(&const { Trigger::draws(Players::EachOpponent) })",
        ),
        (
            "ainok survivalist",
            0,
            "Ability::triggered(&Trigger::TURNED_FACE_UP)",
        ),
        (
            "mastery of the unseen",
            0,
            "Ability::triggered(&const { Trigger::of(TriggerEvent::TurnedFaceUp, "
            "vellum_card::Subject::A(Filter::Whose(&Players::You))) })",
        ),
        (
            "aphetto runecaster",
            0,
            "Ability::triggered(&const { Trigger::of(TriggerEvent::TurnedFaceUp, "
            "vellum_card::Subject::A(Filter::Any)) })",
        ),
        (
            "cryptid inspector",
            1,
            "Ability::triggered(&const { Trigger::of(TriggerEvent::TurnedFaceUp, "
            "vellum_card::Subject::ThisOr(Filter::Whose(&Players::You))) })",
        ),
    ],
)
def test_trigger_expression(
    cards: dict[str, Json], name: str, index: int, builder: str
) -> None:
    raw, build = fixture_trigger(cards, name, index)
    assert head(triggered(raw, build).expression()) == builder


def test_opponent_nth_draw_trigger_in_graveyard(cards: dict[str, Json]) -> None:
    raw, build = fixture_trigger(cards, "dogged detective", 1)
    assert rejected_kind(raw, build) == "ability.zone@graveyard"
    in_graveyard = {**raw, "trigger_zones": ["Graveyard"]}
    assert head(triggered(in_graveyard, build).expression()) == (
        "Ability::triggered(&const { Trigger::draws_nth(Players::EachOpponent, 2) })"
        ".in_graveyard()"
    )


def test_optional_face_up_is_a_may(cards: dict[str, Json]) -> None:
    raw, build = fixture_trigger(cards, "aphetto runecaster")
    assert (
        triggered(raw, build)
        .expression()
        .endswith(".effect(&may(you(), &draw(you(), 1)))")
    )


def rejected_kind(raw: Json, build: Build) -> str:
    with pytest.raises(Unsupported) as rejected:
        triggered(raw, build)
    return rejected.value.node_kind


def test_rejects_a_dropped_ordinal(cards: dict[str, Json]) -> None:
    raw, build = fixture_trigger(cards, "alandra, sky dreamer")
    assert (
        rejected_kind({**raw, "constraint": None}, build) == "triggers:Drawn.constraint"
    )


def test_rejects_a_mismatched_ordinal(cards: dict[str, Json]) -> None:
    raw, build = fixture_trigger(cards, "alandra, sky dreamer")
    constraint = {"type": "NthDrawThisTurn", "n": 3}
    assert (
        rejected_kind({**raw, "constraint": constraint}, build)
        == "triggers:Drawn.constraint"
    )


def test_rejects_a_once_per_turn_draw(cards: dict[str, Json]) -> None:
    raw, build = fixture_trigger(cards, "fate unraveler")
    constraint = {"type": "OncePerTurn"}
    assert rejected_kind({**raw, "constraint": constraint}, build).startswith(
        "constraint"
    )


def test_rejects_an_opponent_target_on_a_you_draw(cards: dict[str, Json]) -> None:
    raw, build = fixture_trigger(cards, "alandra, sky dreamer")
    target = {
        "type": "Typed",
        "type_filters": [],
        "controller": "Opponent",
        "properties": [],
    }
    assert rejected_kind({**raw, "valid_target": target}, build) != ""


def test_rejects_a_compound_face_up_subject(cards: dict[str, Json]) -> None:
    raw, build = fixture_trigger(cards, "mastery of the unseen")
    build.description = ""
    wording = "Whenever a permanent and a creature are turned face up, draw a card."
    changed = {**raw, "description": wording}
    assert rejected_kind(changed, build) == "triggers:TurnFaceUp.description"


def effect(cards: dict[str, Json], name: str, index: int = 0) -> str:
    """The draft of one of the card's triggers."""
    node, build = fixture_trigger(cards, name, index)
    return triggered(node, build).expression()


@pytest.mark.parametrize(
    ("name", "index", "expression"),
    [
        (
            "aether flash",
            0,
            "Effect::DealDamage { to: Recipients::Permanents(that_card()), "
            "amount: Amount::Fixed(2) }",
        ),
        (
            "ambuscade shaman",
            0,
            "modify(that_card(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn)",
        ),
        (
            "abduction",
            1,
            "put_onto_battlefield(&PutOnto { objects: that_card(), under: None, "
            "tapped: false, linked: false, attacking: None, counters: &[], changed: &[], attacking_if: None })",
        ),
        ("cyclopean mummy", 0, "exile(Objects::TriggeredOnIn(Zone::Graveyard))"),
    ],
)
def test_the_triggering_object_is_named_with_its_zone(
    cards: dict[str, Json], name: str, index: int, expression: str
) -> None:
    assert expression in effect(cards, name, index)


def source_of(
    cards: dict[str, Json], name: str, links: list[tuple[str, str, str]]
) -> Target:
    """What the trigger's `TriggeringSource` names after the earlier `links`."""
    node = cast(list[Json], cards[name]["triggers"])[0]
    build = Build(
        description=str(node["description"]),
        trigger_mode=str(node["mode"]),
        trigger_card=node["valid_card"],
        links=links,
    )
    return targets.target({"type": "TriggeringSource"}, build)


def test_sacrificing_itself_leaves_that_creature_the_entering_one(
    cards: dict[str, Json],
) -> None:
    links = [("Sacrifice", "SelfRef", "")]
    assert source_of(cards, "flame-kin war scout", links) == Target(
        objects="that_card()", kind="Parent"
    )


@pytest.mark.parametrize(
    ("name", "links", "why"),
    [
        # A blocker and the blocked creature are two objects.
        ("ashmouth hound", [], "SelfBlocksOrBecomesBlocked"),
        # "A spell that targets this creature": the counter goes on the creature.
        ("lagonna-band trailblazer", [], "EventSpellCast"),
        # After a token is made, "that creature" may be the token.
        ("flame-kin war scout", [("Token", "", "")], "EarlierInstruction"),
    ],
)
def test_an_uncertain_object_is_rejected(
    cards: dict[str, Json], name: str, links: list[tuple[str, str, str]], why: str
) -> None:
    with pytest.raises(Unsupported) as raised:
        source_of(cards, name, links)
    assert raised.value.node_kind == f"target:TriggeringSource@{why}"
