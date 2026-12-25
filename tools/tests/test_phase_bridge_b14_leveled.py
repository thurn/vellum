"""Levelers, Classes and Cases (`bridge/b14_leveled.py`), fed Phase's own JSON for each
card."""

import copy
import json
from pathlib import Path
from typing import cast

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-leveled.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(copy.deepcopy(entry), oracle, context, set())


def drafted(entry: Json) -> list[str]:
    return [found.ability.expression(0) for found in candidates(entry).abilities]


def refusals(entry: Json) -> list[str]:
    return [clause.node_kind for clause in candidates(entry).rejected]


def base(power: int, toughness: int) -> str:
    return (
        f"Modification::SetBasePt(&Amount::Fixed({power}), "
        f"&Amount::Fixed({toughness}))"
    )


def test_each_level_symbol_grants_its_lines() -> None:
    assert drafted(CARDS["guul draz assassin"]) == [
        'Ability::level_up(Cost::mana(mana("{1}{B}")))',
        "Ability::static_ability(&LayerSpec::leveled::<2, 3>(&["
        f"{base(2, 2)}, Modification::grant(0)]))",
        "Ability::static_ability(&LayerSpec::leveled_from::<4>(&["
        f"{base(4, 4)}, Modification::grant(1)]))",
    ]
    assert refusals(CARDS["guul draz assassin"]) == []


def test_a_level_symbol_keeps_its_keywords_and_other_abilities() -> None:
    assert drafted(CARDS["coralhelm commander"])[2] == (
        "Ability::static_ability(&LayerSpec::leveled_from::<4>(&["
        f"{base(4, 4)}, Modification::AddKeywords(Keywords::FLYING), "
        "Modification::grant(0)]))"
    )


def test_a_level_symbol_with_an_unread_line_is_refused() -> None:
    entry = copy.deepcopy(CARDS["guul draz assassin"])
    abilities = cast(list[Json], entry["abilities"])
    abilities[1]["effect"] = {"type": "NoSuchKind"}
    assert refusals(entry) == ["effect:NoSuchKind"]
    assert len(drafted(entry)) == 2


def test_class_bars_and_the_abilities_under_them() -> None:
    said = drafted(CARDS["leader's talent"])
    assert said[:2] == [
        'Ability::level(2, Cost::mana(mana("{2}{W}")))',
        'Ability::level(3, Cost::mana(mana("{3}{W}")))',
    ]
    assert (
        "Ability::triggered(&TRIGGER_0).only_if(&Condition::Is(Objects::TriggeredOn, "
        "with_any_counter())).at_class_level(2).effect(&gain_life(you(), 2))"
    ) in said
    assert refusals(CARDS["leader's talent"]) == []


def test_an_ability_under_a_bar_that_drops_its_level_is_refused() -> None:
    entry = copy.deepcopy(CARDS["leader's talent"])
    triggers = cast(list[Json], entry["triggers"])
    triggers[2]["condition"] = None
    assert refusals(entry) == ["effect:SetClassLevel.level"]


def test_a_case_says_how_it_is_solved_and_marks_what_that_gives() -> None:
    said = drafted(CARDS["case of the shattered pact"])
    assert (
        "Ability::to_solve(&Condition::Compare(Amount::Distinct(Quality::Color, "
        "&permanents(Filter::Whose(&Players::You))), Comparison::Equal, "
        "Amount::Fixed(5)))"
    ) in said
    assert said[0].startswith(
        "Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, "
        "Players::You)).solved().target("
    )
    assert refusals(CARDS["case of the shattered pact"]) == []


def test_a_solved_activated_ability_is_marked() -> None:
    assert any(
        said.startswith(
            'Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::SACRIFICE]))'
            ".solved()"
        )
        for said in drafted(CARDS["case of the filched falcon"])
    )


def test_a_solve_condition_nothing_reads_is_refused() -> None:
    entry = copy.deepcopy(CARDS["case of the shattered pact"])
    entry["solve_condition"] = {"type": "NoSuchKind"}
    assert "card.solve_condition:NoSuchKind" in refusals(entry)
