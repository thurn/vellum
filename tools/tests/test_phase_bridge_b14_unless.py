"""Payments that `Effect::Unless` cannot charge, "any player may" and an "up to one" token
(`bridge/b14_unless.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-unless.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str, raw: dict[str, object] | None = None) -> list[str]:
    """The abilities of the first node of `field`."""
    raw = copy.deepcopy(raw or CARDS[card])
    name = str(raw["name"])
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(name, [name], False)
    entry = shapes.card(raw, lines, context)
    node = cast(list[object], entry[field])[0]
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    if field == "triggers":
        found = phase_draft.triggers.abilities(node, build)
    else:
        found = [phase_draft.compose.ability(node, build)]
    return [each.expression() for each in found] + build.following


def test_a_return_to_hand_is_a_choice_and_then_if_you_did_not() -> None:
    assert draft("karoo", "triggers") == [
        "when_enters(&sequence(&[may_choose(you(), permanents(Filter::All(&["
        "Filter::All(&[Filter::Subtype(Subtype::Plains), Filter::Whose(&Players::You)]), "
        "Filter::Not(&Filter::Tapped)])), Prompt::new(Purpose::ReturnToHandCost)"
        ".most(1).places(Place::Hand, Place::None)), return_to_hand(those()), "
        "if_then(Condition::Not(&Condition::Did), &sacrifice(this()))]))"
    ]


def test_a_return_of_a_word_the_text_does_not_say_is_rejected() -> None:
    raw = copy.deepcopy(CARDS["karoo"])
    raw["oracle_text"] = str(raw["oracle_text"]).replace("untapped Plains", "Plains")
    trigger = cast(list[dict[str, object]], raw["triggers"])[0]
    trigger["description"] = str(trigger["description"]).replace("untapped ", "")
    with pytest.raises(Unsupported) as error:
        draft("karoo", "triggers", raw)
    assert error.value.node_kind == "unless_pay@wording"


@pytest.mark.parametrize(
    ("card", "expected"),
    [
        (
            "cosmic larva",
            "may_pay_cost(you(), Cost::of_parts(&["
            "CostPart::sacrifice_n(Filter::Types(Types::LAND), 2)]))",
        ),
        (
            "junk golem",
            "may(you(), &remove_counters(this(), CounterKind::PlusOne, 1))",
        ),
    ],
)
def test_other_payments_are_offered(card: str, expected: str) -> None:
    assert draft(card, "triggers") == [
        "Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))"
        f".effect(&sequence(&[{expected}, "
        "if_then(Condition::Not(&Condition::Did), &sacrifice(this()))]))"
    ]


def test_any_player_may_is_each_player_in_turn() -> None:
    assert draft("shivan wumpus", "triggers") == [
        "when_enters(&sequence(&[for_each_player(Players::EachPlayer, "
        "&may(that_player(), &sacrifice_chosen(that_player(), "
        "Filter::Types(Types::LAND), 1))), if_then(Condition::Did, "
        "&put_into_library(this(), LibraryPosition::Top))]))"
    ]


def test_any_player_may_take_damage_is_rejected() -> None:
    with pytest.raises(Unsupported) as error:
        draft("browbeat", "abilities")
    assert error.value.node_kind == "ability.optional_for@DealDamage"


def test_an_up_to_one_token_leaves_its_target_optional() -> None:
    (drafted,) = draft("cut in", "abilities")
    assert (
        "TargetSpec::up_to_one(TargetKind::Permanent, Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]))"
    ) in drafted
    assert "create_role(&YOUNG_HERO_ROLE, nth_target(1))" in drafted


def test_one_when_you_do_is_one_reflexive_ability() -> None:
    drafted = draft("ace, fearless rebel", "triggers")
    assert drafted == [
        "whenever_attacks(&sequence(&[may(you(), &sacrifice_chosen(you(), "
        "Filter::Types(Types::ARTIFACT), 1)), reflexive(Condition::Did, 1)]))",
        "Ability::triggered(&Trigger::REFLEXIVE).target(&TargetSpec::up_to_one("
        "TargetKind::Permanent, Filter::Types(Types::CREATURE))"
        ".that_player_controls()).effect(&sequence(&[add_counters(this(), "
        "CounterKind::PlusOne, 1), fight(this(), target())]))",
    ]


def test_returning_another_leaves_out_the_permanent_itself() -> None:
    (drafted,) = draft("quickling", "triggers")
    assert (
        "may_choose(you(), Objects::Other(&permanents(Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]))), "
    ) in drafted
