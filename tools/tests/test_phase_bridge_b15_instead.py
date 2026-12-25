"""An instruction that replaces an earlier sentence, and where the card prints its ability
word (`bridge/b15_instead.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff
from vellum_tools.phase_draft import build
from vellum_tools.phase_draft.bridge import b15_instead

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-instead.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))

NAMED_WORKERS: str = ", ".join(
    "Condition::Compare(Amount::Count(&permanents(Filter::All(&["
    "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), "
    f'Filter::InZone(Zone::Battlefield), Filter::Named("{name}")]))), '
    "Comparison::AtLeast, Amount::Fixed(1))"
    for name in ("Power Plant Worker", "Tower Worker")
)
FEROCIOUS = (
    "Condition::Compare(Amount::Count(&permanents(Filter::All(&["
    "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), "
    "Filter::InZone(Zone::Battlefield), power_at_least(4)]))), "
    "Comparison::AtLeast, Amount::Fixed(1))"
)


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    types = cast(list[str], cast(Json, entry["card_type"])["core_types"])
    spell = bool({"Instant", "Sorcery"} & set(types))
    context = render_diff.context_of(name, [name], spell)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), spell)
    return draft.phase_candidates(copy.deepcopy(entry), oracle, context, set())


@pytest.mark.parametrize(
    ("card", "word", "effect"),
    (
        (
            "mysteries of the deep",
            ("instead_if", "Landfall"),
            "if_else(Condition::Compare(Amount::Tally(Players::You, "
            "Tally::LandsEntered, Span::ThisTurn), Comparison::AtLeast, "
            "Amount::Fixed(1)), &draw(you(), 3), &draw(you(), 2))",
        ),
        (
            "tragic slip",
            ("instead_last", "Morbid"),
            "if_else(Condition::Compare(Amount::Tally(Players::EachPlayer, "
            "Tally::CreaturesDied, Span::ThisTurn), Comparison::AtLeast, "
            "Amount::Fixed(1)), &modify(target(), &[Modification::ModifyPt(-13, -13)], "
            "Duration::EndOfTurn), &modify(target(), &[Modification::ModifyPt(-1, -1)], "
            "Duration::EndOfTurn))",
        ),
        # Both instructions name the one target.
        (
            "crater's claws",
            ("instead_last", "Ferocious"),
            f"if_else({FEROCIOUS}, &Effect::DealDamage {{ to: "
            "Recipients::target(SpecIx::new(0)), amount: Amount::Plus(2, &Amount::X) }, "
            "&Effect::DealDamage { to: Recipients::target(SpecIx::new(0)), "
            "amount: Amount::X })",
        ),
        # Phase writes the metalcraft count twice.
        (
            "galvanic blast",
            ("instead_last", "Metalcraft"),
            "if_else(Condition::Compare(Amount::Count(&permanents(Filter::All(&["
            "Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You), "
            "Filter::InZone(Zone::Battlefield)]))), Comparison::AtLeast, "
            "Amount::Fixed(3)), &deal_damage_to_any_target(4), "
            "&deal_damage_to_any_target(2))",
        ),
        # Both names are needed, and only one of the sentences happens.
        (
            "mine worker",
            ("instead_if", ""),
            f"if_else(Condition::All(&[{NAMED_WORKERS}]), &gain_life(you(), 3), "
            "&gain_life(you(), 1))",
        ),
        (
            "everflame eidolon",
            ("instead_if", ""),
            "if_else(Condition::Is(this(), Filter::Subtype(Subtype::Aura)), "
            "&modify(Objects::AttachedTo, &[Modification::ModifyPt(1, 0)], "
            "Duration::EndOfTurn), &modify(this(), &[Modification::ModifyPt(1, 0)], "
            "Duration::EndOfTurn))",
        ),
    ),
)
def test_the_alternative_and_its_word(
    card: str, word: tuple[str, str], effect: str
) -> None:
    found = candidates(CARDS[card])
    assert found.rejected == ()
    ability = found.abilities[0].ability
    assert ability.effects == (effect,)
    assert ability.later_word == word
    assert len(ability.targets) <= 1


@pytest.mark.parametrize("card", ("mysteries of the deep", "mine worker"))
def test_an_unknown_condition_is_refused(card: str) -> None:
    entry = copy.deepcopy(CARDS[card])
    link = cast(Json, cast(list[Json], entry["abilities"])[0]["sub_ability"])
    cast(Json, link["condition"])["inner"] = {"type": "NoSuchKind"}
    assert [each.node_kind for each in candidates(entry).rejected] == [
        "condition:NoSuchKind"
    ]


@pytest.mark.parametrize(
    "sentence",
    (
        "Metalcraft — ~ deals 4 damage instead.",
        "Metalcraft — If you control three or more artifacts, instead ~ deals 4 damage.",
    ),
)
def test_another_order_of_words_is_refused(sentence: str) -> None:
    entry = copy.deepcopy(CARDS["galvanic blast"])
    link = cast(Json, cast(list[Json], entry["abilities"])[0]["sub_ability"])
    link["description"] = sentence
    assert [each.node_kind for each in candidates(entry).rejected] == [
        "condition:ConditionInstead@words"
    ]


def test_the_words_of_a_face() -> None:
    first = build.Ability("Ability::spell()")
    added = build.Ability(
        "Ability::spell()", ("draw(you(), 1)",), flavor_word="Addendum"
    )
    assert b15_instead.later_word([first, added]) == ("last", "Addendum")
    # The word begins a sentence that is not the last, which no face can say.
    assert isinstance(b15_instead.later_word([first, added, first]), str)
    # Nor can it when the word's part is two instructions.
    longer = build.Ability(
        "Ability::spell()", ("scry(you(), 1)", "draw(you(), 1)"), flavor_word="Addendum"
    )
    assert isinstance(b15_instead.later_word([first, longer]), str)
    both = build.Ability(
        "Ability::activated(Cost::TAP)",
        flavor_word="Threshold",
        later_word=("instead_if", ""),
    )
    assert b15_instead.face_words([first, both]) == [
        'FlavorWord::new(1, "Threshold")',
        'FlavorWord::instead_if(1, "")',
    ]
