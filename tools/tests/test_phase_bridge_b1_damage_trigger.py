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


def test_noncombat_damage_from_a_source_you_control_reads_its_source() -> None:
    node, _ = trigger("chandra's incinerator")
    assert node["damage_kind"] == "NoncombatOnly"
    node, build = trigger("chandra's incinerator")
    (drafted,) = triggers.abilities(node, build)
    assert "Subject::A(" in drafted.builder
    assert "Dealing::Noncombat, DealtTo::Player)" in drafted.builder
    assert ".whose(Players::EachOpponent)" in drafted.builder


def test_a_parent_target_names_the_damaged_creature_only_under_a_creature_recipient() -> (
    None
):
    build = Build()
    parent = {"type": "ParentTarget"}
    build.description = str(trigger("voracious cobra")[0]["description"])
    target = b1_damage_trigger.parent_target(Node(parent, "target"), build, None)
    assert target.objects == "that_card()"
    build.description = str(trigger("abyssal specter")[0]["description"])
    with pytest.raises(Unsupported) as raised:
        b1_damage_trigger.parent_target(Node(parent, "target"), build, None)
    assert raised.value.node_kind == "target:ParentTarget@DamageDone"
    build.description = "When this creature enters, destroy target creature."
    with pytest.raises(Unsupported) as raised:
        b1_damage_trigger.parent_target(Node(parent, "target"), build, None)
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
            Node({"type": "ParentTarget"}, "target"), build, None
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
        Node({"type": "ParentTarget"}, "target"), build, None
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


def untargeted(
    card: str, trigger_card: object, links: list[tuple[str, str, str]], consumer: str
) -> Build:
    """A build that has read `links` of the card's ability, as when the link with the
    `ParentTarget` is read, with no target among them."""
    entry = CARDS[card]
    build = Build()
    build.description = str(entry["oracle_text"]).split("\n")[-1]
    build.links = links
    build.consumer = consumer
    if trigger_card is not None:
        build.trigger_mode = "Any"
        build.trigger_card = trigger_card
    return build


def untargeted_objects(build: Build) -> str:
    return b1_damage_trigger.parent_target(
        Node({"type": "ParentTarget"}, "target"), build, None
    ).objects


def test_a_parent_target_of_the_first_link_of_a_trigger_is_the_triggering_object() -> (
    None
):
    # Miirym: "create a token that's a copy of it", `valid_card` a typed filter.
    node, _ = trigger("miirym, sentinel wyrm")
    build = untargeted("miirym, sentinel wyrm", node["valid_card"], [], "CopyTokenOf")
    assert untargeted_objects(build) == "that_card()"
    # Genji Glove: "untap it", `valid_card` the equipped creature.
    node, _ = trigger("genji glove")
    build = untargeted("genji glove", node["valid_card"], [], "Untap")
    assert untargeted_objects(build) == "that_card()"


def test_a_parent_target_after_a_mass_effect_is_those() -> None:
    # Rally to Battle: "Creatures you control get +1/+3 until end of turn. Untap them."
    build = untargeted("rally to battle", None, [("PumpAll", "Typed", "")], "Untap")
    assert untargeted_objects(build) == "those()"
    assert (
        chain("rally to battle")[1] == "Effect::Untap(those())"
    ), "the whole spell reads the same"


def test_a_parent_target_after_exiling_itself_is_those() -> None:
    assert chain("flickering spirit")[1] == (
        "put_onto_battlefield(&PutOnto { objects: those(), under: None, tapped: false, "
        "linked: false, attacking: None, counters: &[], changed: &[], attacking_if: None })"
    )


def test_a_parent_target_of_a_granted_trigger_is_its_own_permanent() -> None:
    granted = CARDS["abnormal endurance"]["abilities"]
    assert isinstance(granted, list)
    inner = granted[0]["effect"]["static_abilities"][0]["modifications"][2]["trigger"]
    build = untargeted("abnormal endurance", inner["valid_card"], [], "ChangeZone")
    assert untargeted_objects(build) == "this()"
    # Celestial Gatekeeper: "exile it" in a trigger of its own death.
    node, _ = trigger("celestial gatekeeper")
    build = untargeted("celestial gatekeeper", node["valid_card"], [], "ChangeZone")
    assert untargeted_objects(build) == "this()"


def test_a_parent_target_with_nothing_before_it_stays_rejected() -> None:
    # Wrack with Madness: "Target creature deals damage to itself": Phase keeps the target
    # only as `damage_source`, so the `ParentTarget` has nothing to name.
    build = untargeted("wrack with madness", None, [], "DealDamage")
    with pytest.raises(Unsupported) as raised:
        untargeted_objects(build)
    assert raised.value.node_kind == "target:ParentTarget@NoTarget"
    # Neighbouring shape: a link before it that is not a mass effect or a self-exile.
    build = untargeted("rally to battle", None, [("Destroy", "Typed", "")], "Untap")
    with pytest.raises(Unsupported):
        untargeted_objects(build)


def test_a_creature_you_control_dealing_combat_damage_to_a_player() -> None:
    node, build = trigger("larceny")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder.startswith(
        "Ability::triggered(&Trigger::deals_damage(Subject::A("
    )
    assert "Dealing::Combat, DealtTo::Player)" in drafted.builder


def test_a_goblin_you_control_reads_its_source_before_the_optional_effect() -> None:
    # "You may create a token" is the trigger's `optional`, which this reader does not say.
    node, build = trigger("boggart mob")
    assert node["optional"] is True
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind != "DamageDone.valid_source:Typed"


def test_equipped_creature_dealing_combat_damage_to_a_player() -> None:
    node, build = trigger("bloodforged battle-axe")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::triggered(&Trigger::deals_damage(Subject::AttachedTo, "
        "Dealing::Combat, DealtTo::Player))"
    )


def test_enchanted_creature_dealing_damage_to_anything() -> None:
    node, build = trigger("armadillo cloak")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::triggered(&Trigger::deals_damage(Subject::AttachedTo, "
        "Dealing::Any, DealtTo::Anything))"
    )


def test_a_filtered_source_with_a_creature_recipient_stays_rejected() -> None:
    # The kernel's listener refuses `Subject::A` with `DealtTo::Permanent`.
    assert rejection("greatbow doyen") == "DamageDone.valid_source:Typed"
