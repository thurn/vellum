"""The reader of Phase's source-side `DamageDone` trigger (`bridge/b1_damage_trigger.py`),
fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import Build, Unsupported, triggers
from vellum_tools.phase_draft.compose import ability
from vellum_tools.phase_draft.bridge import b1_damage_trigger
from vellum_tools.phase_draft.node import Node

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b1-damage-trigger.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def trigger(card: str) -> tuple[dict[str, object], Build]:
    """A copy of the card's damage trigger node and a build with the card's Oracle lines."""
    entry = CARDS[card]
    build = Build()
    build.oracle_lines = str(entry["oracle_text"]).split("\n")
    nodes = entry["triggers"]
    assert isinstance(nodes, list)
    node = copy.deepcopy(nodes[0])
    assert isinstance(node, dict)
    return node, build


def rejection(card: str) -> str:
    node, build = trigger(card)
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    return raised.value.node_kind


def test_voracious_cobra_destroys_the_creature_it_dealt_combat_damage_to() -> None:
    node, build = trigger("voracious cobra")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE)"
    )
    assert drafted.effects == ("destroy(that_card())",)


def test_kashi_tribe_warriors_reads_its_trigger_and_tap_but_not_the_stay_tapped() -> (
    None
):
    # The tap is read; the generic effect that keeps the creature tapped is not, since
    # Phase calls "it" (the damaged creature) `SelfRef`, which would read as this one.
    assert rejection("kashi-tribe warriors") == "generic_static.affected@SelfRef"


def test_a_null_recipient_is_read_from_the_exact_wording() -> None:
    node, build = trigger("aisha of sparks and smoke")
    build.description = str(node["description"])
    reading = Node(node, "trigger")
    assert b1_damage_trigger.recipient(reading, build, "combat ") == (
        "DealtTo::Anything",
        "",
    )


def test_a_null_recipient_whose_wording_names_another_is_rejected() -> None:
    assert rejection("dinosaur hunter") == "DamageDone.valid_target:null"


def test_noncombat_damage_from_a_source_you_control_is_rejected_by_its_source() -> None:
    node, _ = trigger("chandra's incinerator")
    assert node["damage_kind"] == "NoncombatOnly"
    assert rejection("chandra's incinerator") == "DamageDone.valid_source:Typed"


def test_a_parent_target_names_the_damaged_creature_only_under_a_creature_recipient() -> (
    None
):
    build = Build()
    parent = {"type": "ParentTarget"}
    build.description = str(trigger("voracious cobra")[0]["description"])
    target = b1_damage_trigger.parent_target(Node(parent, "target"), build, 0)
    assert target.objects == "that_card()"
    build.description = str(trigger("abyssal specter")[0]["description"])
    with pytest.raises(Unsupported) as raised:
        b1_damage_trigger.parent_target(Node(parent, "target"), build, 0)
    assert raised.value.node_kind == "target:ParentTarget@DamageDone"
    build.description = "When this creature enters, destroy target creature."
    with pytest.raises(Unsupported) as raised:
        b1_damage_trigger.parent_target(Node(parent, "target"), build, 0)
    assert raised.value.node_kind == "target:ParentTarget@NoTarget"


def spell_reading(card: str, targets: int = 1) -> tuple[Build, str]:
    """A build with the card's spell text and `targets` targets already read, as when its
    second clause is read, and the kind that its `ParentTarget` is rejected with."""
    entry = CARDS[card]
    abilities = entry["abilities"]
    assert isinstance(abilities, list)
    build = Build()
    build.description = str(abilities[0]["description"])
    build.targets = ["TargetSpec::creature()"] * targets
    return build, build.description


def parent_kind(card: str, targets: int = 1, moved: str = "") -> str:
    build, _ = spell_reading(card, targets)
    build.moved = moved
    with pytest.raises(Unsupported) as raised:
        b1_damage_trigger.parent_target(
            Node({"type": "ParentTarget"}, "target"), build, 0
        )
    return raised.value.node_kind


@pytest.mark.parametrize(
    "card",
    [
        "gift of the viper",
        "slip out the back",
        "puncture bolt",
        "unexpected fangs",
    ],
)
def test_a_parent_target_is_the_one_target_when_the_text_says_it_stays(
    card: str,
) -> None:
    build, _ = spell_reading(card)
    target = b1_damage_trigger.parent_target(
        Node({"type": "ParentTarget"}, "target"), build, 0
    )
    assert target.objects == "target()"


def test_a_parent_target_with_a_second_target_is_a_gap_of_its_own() -> None:
    assert parent_kind("ambuscade") == "target:ParentTarget@SecondTarget"


def test_a_parent_target_of_an_object_that_moved_is_a_gap_of_its_own() -> None:
    assert parent_kind("blur", moved="left") == "target:ParentTarget@Moved"


def test_a_parent_target_of_a_destroyed_object_is_moved() -> None:
    assert (
        parent_kind("consign to the pit", moved="left") == "target:ParentTarget@Moved"
    )


def test_a_parent_target_of_a_controller_is_a_gap_of_its_own() -> None:
    assert parent_kind("blur of blades") == "target:ParentTarget@Controller"


def test_a_parent_target_under_a_replacement_is_a_gap_of_its_own() -> None:
    assert parent_kind("lava coil") == "target:ParentTarget@Replacement"
    assert parent_kind("that's rough buddy") == "target:ParentTarget@Replacement"


def test_a_parent_target_with_no_target_before_it_is_a_gap_of_its_own() -> None:
    assert parent_kind("slip out the back", 0) == "target:ParentTarget@NoTarget"


def chain(card: str, links: int | None = None) -> tuple[str, ...]:
    """The effects of the card's spell, cut to its first `links` links when given."""
    abilities = CARDS[card]["abilities"]
    assert isinstance(abilities, list)
    value = copy.deepcopy(abilities[0])
    link = value
    for _ in range((links or 0) - 1):
        link = link["sub_ability"]
    if links:
        link["sub_ability"] = None
    return ability(value, Build()).effects


def test_a_target_that_stays_is_named_again_by_target() -> None:
    # Act of Aggression: gain control, then untap that creature. The haste link after them
    # is a different gap, so the chain is cut after the untap.
    assert chain("act of aggression", 2) == (
        "modify(target(), &[Modification::Control], Duration::EndOfTurn)",
        "Effect::Untap(target())",
    )


def test_the_controller_of_a_destroyed_target_is_read_by_last_known_information() -> (
    None
):
    assert chain("peak eruption") == (
        "destroy(target())",
        "deal_damage_to(controller_of(target()), 3)",
    )


def test_a_flicker_returns_what_the_exile_moved_by_those() -> None:
    assert chain("cloudshift")[1].startswith(
        "put_onto_battlefield(&PutOnto { objects: those(), under: Some(you()),"
    )


def test_a_sacrifice_unless_the_controller_pays_wraps_the_sacrifice() -> None:
    node, build = trigger("rupture spire")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.effects == ('unless_pays(&sacrifice(this()), you(), mana("{1}"))',)


def test_a_sacrifice_unless_something_else_is_done_stays_rejected() -> None:
    # Phase has no `unless_pay` for "unless you return a basic land card", so the
    # sacrifice would read as unconditional.
    assert rejection("harvest wurm") == "target:ParentTarget"
