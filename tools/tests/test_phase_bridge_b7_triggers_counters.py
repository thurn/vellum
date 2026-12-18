"""Draft the Saga, counter, Siege and Class triggers from the pinned Phase data."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, triggers
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.registry import CONSTRAINTS, TRIGGER_LISTS, TRIGGERS

CARDS: dict[str, Json] = json.loads(
    (
        Path(__file__).parent / "fixtures/phase-bridge-b7-triggers-counters.json"
    ).read_text()
)


def trigger(card: str, index: int = 0) -> Json:
    nodes = cast(list[Json], CARDS[card]["triggers"])
    return copy.deepcopy(nodes[index])


def candidates(card: str) -> draft.PhaseCandidates:
    entry = CARDS[card]
    name = str(entry["name"])
    face = render_diff.Face(name, str(entry["oracle_text"]), False)
    return draft.phase_candidates(
        entry, face, render_diff.context_of(name, [name], False), set()
    )


def test_saga_chapter() -> None:
    expected = (
        "Ability::chapter(1).target(&TargetSpec::one(TargetKind::Permanent, "
        "Filter::Not(&Filter::Types(Types::LAND)))).effect(&destroy(target()))"
    )
    assert (
        triggers.triggered(trigger("awaken the honored dead")).expression() == expected
    )
    (first,) = candidates("awaken the honored dead").abilities
    assert first.ability.expression() == expected
    assert tuple(after.expression() for after in first.following) == (
        "Ability::chapter(2).effect(&mill(you(), 3))",
    )


def test_consecutive_saga_chapters_share_one_ability() -> None:
    # An Unearthly Child reaches RevealUntil's Doctor subtype filter, which the effect's
    # filter reader does not handle yet. Forging the Tyrite Sword has a readable shared body.
    assert "target.type_filters: unsupported type {'Subtype': 'Doctor'}" in {
        clause.reason for clause in candidates("an unearthly child").rejected
    }
    (group,) = candidates("forging the tyrite sword").abilities
    assert group.text.strip() == "I, II — Create a Treasure token."
    assert group.ability.expression() == (
        "Ability::chapters::<1, 2>().effect(&create_tokens(you(), &TREASURE, 1))"
    )
    assert group.following == ()


def test_nonconsecutive_saga_chapters_are_rejected() -> None:
    found = candidates("blink")
    assert not found.abilities
    assert "triggers:CounterAdded.chapters" in {
        clause.node_kind for clause in found.rejected
    }


def test_shared_saga_chapters_must_have_the_same_body() -> None:
    entry = copy.deepcopy(CARDS["forging the tyrite sword"])
    nodes = cast(list[Json], entry["triggers"])
    nodes[1]["execute"] = trigger("awaken the honored dead", 1)["execute"]
    name = str(entry["name"])
    face = render_diff.Face(name, str(entry["oracle_text"]), False)
    result = draft.phase_candidates(
        entry, face, render_diff.context_of(name, [name], False), set()
    )
    assert any(
        clause.node_kind == "triggers:CounterAdded.chapters"
        and clause.reason.startswith("Unmatched Saga chapter bodies")
        for clause in result.rejected
    )


def test_counters_put_on_typed_subject() -> None:
    assert triggers.triggered(trigger("shalai and hallar")).expression() == (
        "Ability::triggered(&const { Trigger::counters_put(Some(CounterKind::PlusOne), "
        "vellum_card::Subject::A(Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You)]))).batched() })"
        ".target(&TargetSpec::opponent()).effect(&Effect::DealDamage { "
        "to: Recipients::Players(target_player()), amount: Amount::Carried })"
    )
    assert triggers.triggered(trigger("enduring scalelord")).expression() == (
        "Ability::triggered(&const { Trigger::counters_put(Some(CounterKind::PlusOne), "
        "vellum_card::Subject::Another(Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You)]))).batched() })"
        ".effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1)))"
    )


def test_unbatched_counter_placement_and_catalog_kind() -> None:
    raw = trigger("fathom mage")
    expected = (
        "Ability::triggered(&const { Trigger::counters_put(Some(CounterKind::PlusOne), "
        "vellum_card::Subject::This) }).effect(&may(you(), &draw(you(), 1)))"
    )
    assert triggers.triggered(raw).expression() == expected
    wording = str(raw["description"])
    raw["description"] = wording.replace("a +1/+1", "an oil")
    assert triggers.triggered(raw).expression() == expected.replace("PlusOne", "Oil")
    raw["description"] = wording.replace("+1/+1", "unknown")
    with pytest.raises(Unsupported) as raised:
        triggers.triggered(raw)
    assert raised.value.node_kind == "triggers:CounterAdded.description"


@pytest.mark.parametrize(
    ("card", "index"),
    [
        ("casey jones, back alley brute", 1),
        ("baron von count", 1),
        ("midnight clock", 1),
        ("doom reigns supreme", 1),
        ("athreos, shroud-veiled", 2),
        ("botanical brawler", 0),
    ],
)
def test_ambiguous_counter_added_wording_is_rejected(card: str, index: int) -> None:
    with pytest.raises(Unsupported) as raised:
        triggers.triggered(trigger(card, index))
    assert raised.value.node_kind == "triggers:CounterAdded.description"


def test_siege() -> None:
    raw = trigger("invasion of ixalan", 1)
    assert triggers.triggered(raw).expression() == "Ability::siege()"
    execute = cast(Json, raw["execute"])
    cast(Json, cast(Json, execute["sub_ability"])["effect"])["cast_transformed"] = False
    with pytest.raises(Unsupported) as raised:
        triggers.triggered(raw)
    assert raised.value.node_kind == "triggers:CounterRemoved.execute"


def test_other_counter_removed_wording_is_rejected() -> None:
    with pytest.raises(Unsupported) as raised:
        triggers.triggered(trigger("aeon chronicler"))
    assert raised.value.node_kind == "triggers:CounterRemoved.description"


def test_only_once_each_turn() -> None:
    assert triggers.triggered(trigger("vadmir, new blood")).expression() == (
        "Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME).triggers_once_each_turn()"
        ".effect(&add_counters(this(), CounterKind::PlusOne, 1))"
    )
    assert triggers.triggered(trigger("chance-met elves")).expression() == (
        "Ability::triggered(&Trigger::scries(Players::You)).triggers_once_each_turn()"
        ".effect(&add_counters(this(), CounterKind::PlusOne, 1))"
    )
    assert triggers.triggered(trigger("dusk legion duelist")).expression() == (
        "Ability::triggered(&const { Trigger::counters_put(Some(CounterKind::PlusOne), "
        "vellum_card::Subject::This).batched() }).triggers_once_each_turn().effect(&draw(you(), 1))"
    )


@pytest.mark.parametrize(
    ("card", "key"),
    [("axgard artisan", "first-time"), ("ancient cornucopia", "do-once")],
)
def test_other_once_per_turn_constraints_keep_their_dispatch_keys(
    card: str, key: str
) -> None:
    raw = trigger(card)
    assert (
        triggers.constraint_key(raw["constraint"], str(raw["description"]))
        == f"OncePerTurn:{key}"
    )


def test_once_per_turn_requires_the_exact_final_sentence() -> None:
    raw = trigger("chance-met elves")
    description = str(raw["description"])
    for wording, expected in (
        (description.replace("only once", "a second time"), "constraint:OncePerTurn"),
        (description + " Draw a card.", "constraint:OncePerTurn:only-once"),
    ):
        raw["description"] = wording
        with pytest.raises(Unsupported) as raised:
            triggers.limited(raw["constraint"], Build(description=wording), "builder")
        assert raised.value.node_kind == expected


def test_class_level_is_applied_once() -> None:
    raw = trigger("wizard class")
    expected = "Ability::becomes_class_level::<2>().effect(&draw(you(), 2))"
    assert triggers.triggered(raw).expression() == expected
    result = candidates("wizard class")
    assert any(
        candidate.ability.expression() == expected for candidate in result.abilities
    )
    build = Build(description=str(raw["description"]))
    assert (
        triggers.limited(raw["constraint"], build, "builder")
        == "builder.at_class_level(2)"
    )
    cast(Json, raw["constraint"])["level"] = 3
    with pytest.raises(Unsupported) as raised:
        triggers.triggered(raw)
    assert raised.value.node_kind == "triggers:ClassLevelGained.description"


def test_bridge_registers_all_readers() -> None:
    assert {"CounterAdded", "CounterRemoved", "ClassLevelGained"} <= set(TRIGGERS)
    assert {"OncePerTurn:only-once", "AtClassLevel"} <= set(CONSTRAINTS)
    assert {"saga_chapters", "class_level_paragraph"} <= {
        reader.__name__ for reader in TRIGGER_LISTS
    }
