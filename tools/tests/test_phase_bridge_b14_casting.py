"""Optional costs a keyword read, ability and spell cost changes, a mode limit and tribal
lords (`bridge/b14_casting.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, registry, shapes

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-casting.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(copy.deepcopy(entry), oracle, context, set())


def drafted(entry: Json) -> str:
    found = candidates(entry).abilities
    return "\n".join(" ".join((a.ability.builder, *a.ability.effects)) for a in found)


@pytest.mark.parametrize(
    ("card", "expression"),
    (
        (
            "heartstone",
            "sources: AbilitySources::Matching(Filter::Types(Types::CREATURE)), "
            "mana_abilities: true, less: 1, min_mana: 1, more: 0, "
            "only: CostedAbilities::Any, targeting: None",
        ),
        (
            "fervent champion",
            "Players::You, AbilityCost { sources: AbilitySources::Any, "
            "mana_abilities: false, less: 3, min_mana: 0, more: 0, "
            "only: CostedAbilities::Equip, "
            "targeting: Some(&Filter::OneOf(&Objects::This))",
        ),
        (
            "khalni hydra",
            'SpellCost::LessManaForEach(&(mana("{G}"), Amount::Count(&permanents('
            "Filter::All(&[Filter::Types(Types::CREATURE), "
            "Filter::Whose(&Players::You), Filter::Colors(Colors::GREEN)]))))",
        ),
        (
            "death-rattle oni",
            "SpellCost::LessBy(&Amount::Times(2, &Amount::Tally(Players::EachPlayer, "
            "Tally::CreaturesDied, Span::ThisTurn)))",
        ),
        (
            "gravebreaker lamia",
            "Players::You, Filter::InZone(Zone::Graveyard), SpellCost::Less(1)",
        ),
        (
            "geyser drake",
            "SpellCost::Less(1))).only_if("
            "&Condition::Not(&Condition::TurnOf(Players::You)))",
        ),
        (
            "centaur omenreader",
            "SpellCost::Less(2))).only_if("
            "&Condition::Is(Objects::This, Filter::Tapped))",
        ),
        (
            "gala greeters",
            "Modal::choose(ModeCount::ONE_UNCHOSEN_THIS_TURN, ",
        ),
        (
            "sporecrown thallid",
            "affected: Objects::Other(&permanents(Filter::All(&[Filter::All(&["
            "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]), "
            "Filter::AnyOf(&[Filter::Subtype(Subtype::Fungus), "
            "Filter::Subtype(Subtype::Saproling)])])))",
        ),
    ),
)
def test_casting_readers_say_the_vocabulary(card: str, expression: str) -> None:
    assert expression in drafted(CARDS[card])


def additional_cost(card: str, key: str, casting: list[str]) -> list[object]:
    """What the reader of `card`'s optional cost adds, after its keyword's `casting`."""
    raw = copy.deepcopy(CARDS[card])
    name = str(raw["name"])
    lines = str(raw["oracle_text"]).split("\n")
    entry = shapes.card(raw, lines, render_diff.context_of(name, [name], False))
    build = Build(oracle_lines=lines, card_type=entry["card_type"], casting=casting)
    reader = registry.CARD_FIELDS.reader(key)
    return list(reader(entry["additional_cost"], build))


@pytest.mark.parametrize(
    ("card", "key", "casting"),
    (
        (
            "gary clone",
            "additional_cost:Optional:None",
            'CastingOption::squad(mana("{2}"))',
        ),
        (
            "aethertow",
            "additional_cost:Optional:TapCreatures",
            "CastingOption::Conspire",
        ),
        ("ice out", "additional_cost:Optional:Sacrifice", "CastingOption::Bargain"),
    ),
)
def test_a_keywords_cost_is_dropped_only_after_its_keyword(
    card: str, key: str, casting: str
) -> None:
    assert additional_cost(card, key, [casting]) == []
    with pytest.raises(Unsupported):
        additional_cost(card, key, [])


@pytest.mark.parametrize(
    ("card", "found"),
    (
        ("heartstone", '"minimum_mana"'),
        ("gravebreaker lamia", '"Graveyard"'),
        ("sporecrown thallid", '"Saproling"'),
    ),
)
def test_an_unknown_kind_is_refused(card: str, found: str) -> None:
    text = json.dumps(CARDS[card]["static_abilities"])
    assert found in text
    invented = '"NoSuchKind"' if found != '"minimum_mana"' else '"no_such_field"'
    entry = {
        **CARDS[card],
        "static_abilities": json.loads(text.replace(found, invented)),
    }
    assert candidates(entry).rejected
