"""Triggered abilities: turn steps, zone changes, attacks and blocks, read from the Phase
JSON of real cards, and the neighbouring shapes that are rejected."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, phase_draft
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.hoist import hoisted_trigger
from vellum_tools.phase_draft.node import Unsupported
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-triggers.json"
SUBJECT = "vellum_card::Subject"
EVENT = "vellum_card::TriggerEvent"


def trigger(key: str) -> card_store.Json:
    rows = cast(dict[str, card_store.Json], json.loads(FIXTURE.read_text()))
    return cast(card_store.Json, copy.deepcopy(rows[key]["trigger"]))


def drafted(key: str, simple: bool = False) -> str:
    """The ability's builder, with its effect, in the form the draft stores. With `simple`,
    the effect is replaced by a life gain, so the test reads the trigger alone."""
    value = trigger(key)
    if simple:
        assert isinstance(value, dict)
        patron = trigger("patron of the kitsune#0")
        assert isinstance(patron, dict)
        execute = cast(dict[str, object], patron["execute"])
        value["execute"] = {**execute, "optional": False}
        value["optional"] = False
    result = abilities(value, Build())
    assert len(result) == 1
    return result[0].builder + "".join(f".effect(&{e})" for e in result[0].effects)


def rejected(value: object) -> str:
    with pytest.raises(Unsupported) as error:
        abilities(value, Build())
    return error.value.node_kind


@pytest.mark.parametrize(
    ("key", "head"),
    [
        (
            "abzan beastmaster#0",
            "Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))",
        ),
        (
            "barbed wire#0",
            "Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))",
        ),
        (
            "abhorrent oculus#0",
            "Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))",
        ),
        (
            "air nomad student#0",
            "Ability::triggered(&Trigger::step(TurnStep::End, Players::You))",
        ),
        (
            "beckoning will-o'-wisp#0",
            "Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))",
        ),
        (
            "four knocks#0",
            "Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))",
        ),
    ],
)
def test_step_triggers_take_the_player_from_the_constraint(key: str, head: str) -> None:
    assert drafted(key).startswith(head)


def test_step_trigger_with_an_intervening_if_and_an_optional_effect() -> None:
    assert drafted("nim abomination#0") == (
        "Ability::triggered(&Trigger::step(TurnStep::End, Players::You))"
        ".only_if(&Condition::Is(this(), Filter::Not(&Filter::Tapped)))"
        ".effect(&lose_life(you(), 3))"
    )
    assert drafted("ajani's mantra#0") == (
        "Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))"
        ".effect(&may(you(), &gain_life(you(), 1)))"
    )


def test_step_trigger_rejects_a_constraint_that_disagrees_with_its_words() -> None:
    value = trigger("barbed wire#0")
    assert isinstance(value, dict)
    value["constraint"] = {"type": "OnlyDuringYourTurn"}
    assert rejected(value) == "trigger:Phase.wording"


def test_step_trigger_rejects_the_players_of_other_wording() -> None:
    # "the upkeep of enchanted creature's controller" names no player Phase gives.
    assert rejected(trigger("apathy#0")) == "trigger:Phase.wording"
    # An effect on "that player" would be read as the ability's controller.
    assert rejected(trigger("dictate of kruphix#0")) == "trigger:Phase.that-player"


@pytest.mark.parametrize(
    ("key", "head"),
    [
        ("aurochs#0", "Ability::triggered(&Trigger::ATTACKS)"),
        (
            "patron of the kitsune#0",
            f"Ability::triggered(&const {{ Trigger::of({EVENT}::Attacks, "
            f"{SUBJECT}::A(Filter::Types(Types::CREATURE))) }})",
        ),
        (
            "aqueous form#0",
            f"Ability::triggered(&const {{ Trigger::of({EVENT}::Attacks, "
            f"{SUBJECT}::AttachedTo) }})",
        ),
        (
            "a-public enemy#0",
            f"Ability::triggered(&const {{ Trigger::of({EVENT}::Dies, "
            f"{SUBJECT}::AttachedTo) }})",
        ),
        (
            "a-celebrity fencer#0",
            f"Ability::triggered(&const {{ Trigger::of({EVENT}::Enters, "
            f"{SUBJECT}::Another(Filter::Types(Types::CREATURE))) }})",
        ),
        (
            "algae gharial#0",
            f"Ability::triggered(&const {{ Trigger::of({EVENT}::Dies, "
            f"{SUBJECT}::Another(Filter::Types(Types::CREATURE))) }})",
        ),
        (
            "extractor demon#0",
            f"Ability::triggered(&const {{ Trigger::of({EVENT}::Leaves, "
            f"{SUBJECT}::Another(Filter::Types(Types::CREATURE))) }})",
        ),
        ("thalakos seer#0", "Ability::triggered(&Trigger::LEAVES)"),
        ("chambered nautilus#0", "Ability::triggered(&Trigger::BECOMES_BLOCKED)"),
        ("brushwagg#0", "Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED)"),
        (
            "fearless swashbuckler#0",
            "Ability::triggered(&Trigger::attack(Players::You))",
        ),
    ],
)
def test_event_triggers_of_an_object(key: str, head: str) -> None:
    assert drafted(key).startswith(head)


def test_optional_trigger_wraps_its_effect_in_may() -> None:
    assert drafted("chambered nautilus#0").endswith(
        ".effect(&may(you(), &draw(you(), 1)))"
    )


def test_face_down_subject_of_a_leaving_trigger_is_rejected() -> None:
    value = trigger("algae gharial#0")
    assert isinstance(value, dict)
    subject = cast(dict[str, list[object]], value["valid_card"])
    subject["properties"].append({"type": "FaceDown"})
    assert rejected(value) == "properties:FaceDown.leaves"


def test_optional_trigger_rejects_a_mismatch_with_its_effect() -> None:
    value = trigger("chambered nautilus#0")
    assert isinstance(value, dict)
    cast(dict[str, object], value["execute"])["optional"] = False
    assert rejected(value) == "trigger.optional"


def test_events_reject_the_words_phase_drops() -> None:
    # "attacks you", "blocks a creature" and "blocks or becomes blocked by a creature"
    # name more than the event, and Phase leaves them out of its node.
    value = trigger("patron of the kitsune#0")
    assert isinstance(value, dict)
    value["description"] = "Whenever a creature attacks you, you may gain 1 life."
    assert rejected(value) == "trigger:Attacks.wording"
    assert rejected(trigger("aether membrane#0")) == "trigger:Blocks.wording"
    assert (
        rejected(trigger("aisling leprechaun#0"))
        == "trigger:BlocksOrBecomesBlocked.wording"
    )


def test_zone_change_rejects_pairs_of_zones_without_an_event() -> None:
    value = trigger("a-celebrity fencer#0")
    assert isinstance(value, dict)
    value["origin"] = "Hand"
    assert rejected(value).startswith("trigger:ChangesZone.zones")


def test_registered_modes_are_the_ones_of_this_family() -> None:
    for mode in (
        "Phase",
        "ChangesZone",
        "LeavesBattlefield",
        "Attacks",
        "Blocks",
        "BecomesBlocked",
        "YouAttack",
    ):
        assert mode in phase_draft.triggers.TRIGGERS


def test_step_wordings_of_the_end_step_and_each_of_your_main_phases() -> None:
    assert drafted("arc runner#0").startswith(
        "Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))"
    )
    assert drafted("kirri, talented sprout#0").startswith(
        "Ability::triggered(&Trigger::step(TurnStep::PostcombatMain, Players::You))"
    )
    # The same words in an upkeep are a neighbouring shape that stays rejected.
    value = trigger("arc runner#0")
    assert isinstance(value, dict)
    value["phase"] = "Upkeep"
    assert rejected(value) == "trigger:Phase.wording"


def test_graveyard_wording_is_for_a_noncreature_subject() -> None:
    assert drafted("audacity#0").startswith("Ability::triggered(&Trigger::DIES)")
    build = Build()
    value = trigger("ashiok's reaper#0")
    assert isinstance(value, dict)
    abilities(value, build)
    assert build.statics[0].startswith(
        f"const TRIGGER_0: Trigger = Trigger::of({EVENT}::Dies, "
        f"{SUBJECT}::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), "
        "Filter::Whose(&Players::You)]))"
    )
    # Said of a creature, the long form is not Oracle's wording ("dies").
    value = trigger("ashiok's reaper#0")
    assert isinstance(value, dict)
    subject = value["valid_card"]
    assert isinstance(subject, dict)
    subject["type_filters"] = ["Creature"]
    assert rejected(value) == "trigger:Dies.wording"


ATTACK = "Ability::triggered("


@pytest.mark.parametrize(
    ("key", "head"),
    [
        (
            "abyssal nightstalker#attack",
            "Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)",
        ),
        (
            "alacrian jaguar#attack",
            "Ability::triggered(&Trigger::ATTACKS)"
            ".triggers_while(&Condition::Is(Objects::This, Filter::Saddled))",
        ),
        (
            "preacher of the schism#attack",
            "Ability::triggered(&Trigger::ATTACKS.attacking(Players::MostLife))",
        ),
        (
            "sigil of valor#attack",
            "Ability::triggered(&const { Trigger::attacks_alone("
            f"{SUBJECT}::AttachedTo, Players::You) }})",
        ),
    ],
)
def test_attack_qualifiers(key: str, head: str) -> None:
    assert drafted(key, True).startswith(head)


def test_attack_alone_of_a_subtype_you_control() -> None:
    # The slice inside `Filter::AnyOf(&[..])` is not promoted to a static inside a
    # `&const { }` block (E0716), so the trigger is a card-local `const` instead.
    value = trigger("akki ronin#attack")
    assert isinstance(value, dict)
    build = Build()
    result = abilities(value, build)
    assert result[0].builder == "Ability::triggered(&TRIGGER_0)"
    assert len(build.statics) == 1
    assert build.statics[0].startswith(
        "const TRIGGER_0: Trigger = Trigger::attacks_alone("
        f"{SUBJECT}::A(Filter::AnyOf(&["
    )
    assert build.statics[0].endswith(", Players::You);")
    assert "&const" not in build.statics[0]


def test_trigger_without_a_slice_stays_inline() -> None:
    build = Build()
    head = "Ability::triggered(&const { Trigger::attacks_alone(X, Players::You) })"
    assert hoisted_trigger(head, build) == head
    assert not build.statics


def test_attack_first_time_each_turn() -> None:
    assert drafted("aurelia, the warleader#attack", True).startswith(
        "Ability::triggered(&Trigger::ATTACKS).first_time_each_turn()"
    )


def test_attack_first_time_needs_the_constraint() -> None:
    value = trigger("aurelia, the warleader#attack")
    value["constraint"] = None
    assert rejected(value) == "trigger:Attacks.constraint"


def test_attack_other_qualifiers_stay_rejected() -> None:
    # Phase drops "while you control two or more artifacts" without a condition.
    assert rejected(trigger("brazen blademaster#attack")) == "trigger:Attacks.wording"
    # "attacks one of your opponents" is not a player the kernel accepts for the event.
    assert rejected(trigger("kaalia of the vast#attack")) == "trigger:Attacks.wording"
    value = trigger("kaalia of the vast#attack")
    value["description"] = "Whenever a creature attacks you, draw a card."
    assert rejected(value) == "trigger:Attacks.wording"


def test_that_creature_of_a_block_trigger_is_the_blocker() -> None:
    assert drafted("sylvan basilisk#0").endswith(".effect(&destroy(that_card()))")


def test_a_block_trigger_with_an_unknown_target_is_refused() -> None:
    value = trigger("sylvan basilisk#0")
    assert isinstance(value, dict)
    execute = cast(dict[str, dict[str, object]], value["execute"])
    execute["effect"]["target"] = {"type": "NoSuchKind"}
    assert rejected(value) == "target:NoSuchKind"
