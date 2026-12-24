"""The readers of triggers on groups and on moves between zones (`bridge/b13_moves.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-moves.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def trigger_of(card: str, index: int = -1) -> tuple[dict[str, object], Build]:
    # The drafter drops reminder text and reshapes Phase's nodes before any reader.
    raw = copy.deepcopy(CARDS[card])
    context = render_diff.context_of(str(raw["name"]), [str(raw["name"])])
    text = str(raw["oracle_text"])
    lines = render_diff.strip_reminder_text(text, context).splitlines()
    entry = shapes.card(raw, lines, context)
    triggers = entry["triggers"]
    assert isinstance(triggers, list)
    # The group or zone trigger is usually each card's last.
    return triggers[index], Build(oracle_lines=lines, card_type=entry["card_type"])


def drafted(node: dict[str, object], build: Build) -> str:
    (ability,) = phase_draft.triggers.abilities(node, build)
    return ability.expression()


def refused(node: dict[str, object], build: Build) -> str:
    with pytest.raises(Unsupported) as error:
        phase_draft.triggers.abilities(node, build)
    return error.value.node_kind


def test_cards_leaving_your_graveyard() -> None:
    assert drafted(*trigger_of("spirit mascot")) == (
        "Ability::triggered(&const { Trigger::leaves_graveyard(Players::You, "
        "Filter::Any).batched() }).effect(&add_counters(this(), "
        "CounterKind::PlusOne, 1))"
    )


def test_creature_cards_leaving_your_graveyard() -> None:
    assert drafted(*trigger_of("soul enervation")) == (
        "Ability::triggered(&const { Trigger::leaves_graveyard(Players::You, "
        "Filter::Types(Types::CREATURE)).batched() }).effect(&sequence(&["
        "lose_life(each_opponent(), 1), gain_life(you(), 1)]))"
    )


def test_one_or_more_permanents_enter() -> None:
    node, build = trigger_of("elvish archivist")
    assert drafted(node, build) == (
        "Ability::triggered(&TRIGGER_0).triggers_once_each_turn()"
        ".effect(&draw(you(), 1))"
    )
    assert (
        "Trigger::of(vellum_card::TriggerEvent::Enters, vellum_card::Subject::A("
        "Filter::All(&[Filter::Types(Types::ENCHANTMENT), "
        "Filter::Whose(&Players::You)]))).batched();"
    ) in "".join(build.statics)


def test_put_into_a_graveyard_is_dies() -> None:
    node, build = trigger_of("knucklebone witch")
    assert drafted(node, build) == (
        "Ability::triggered(&TRIGGER_0).effect(&may(you(), "
        "&add_counters(this(), CounterKind::PlusOne, 1)))"
    )
    assert "TriggerEvent::Dies, vellum_card::Subject::A(" in "".join(build.statics)


def test_put_into_a_graveyard_of_a_creature_is_refused() -> None:
    node, build = trigger_of("knucklebone witch")
    node["valid_card"] = {"type": "Typed", "type_filters": ["Creature"]}
    assert refused(node, build) == "trigger:Dies.wording"


def test_a_condition_on_the_object_that_entered() -> None:
    node, build = trigger_of("gruff triplets", 0)
    assert (
        ".only_if(&Condition::Is(Objects::TriggeredOn, " "Filter::Not(&Filter::Token)))"
    ) in drafted(node, build)


def test_a_condition_on_another_move_is_refused() -> None:
    node, build = trigger_of("gruff triplets", 0)
    condition = node["condition"]
    assert isinstance(condition, dict)
    condition["origin"] = "Graveyard"
    assert refused(node, build) == "condition:ZoneChangeObjectMatchesFilter.zones"


def test_a_batched_entry_whose_effect_counts_what_entered_is_refused() -> None:
    node, build = trigger_of("ingenious artillerist")
    assert refused(node, build) == "trigger:Enters.batched.moved:EventContextAmount"


def test_leaving_another_players_graveyard_is_refused() -> None:
    node, build = trigger_of("soul enervation")
    node["description"] = "Whenever one or more creature cards leave a graveyard, draw."
    assert refused(node, build) == "trigger:ChangesZoneAll.leave.wording"
