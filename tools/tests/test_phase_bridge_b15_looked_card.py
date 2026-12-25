"""Later sentences about a looked-at card (`bridge/b15_looked_card.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-looked-card.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(copy.deepcopy(entry), oracle, context, set())


def effects(entry: Json) -> list[str]:
    return [e for a in candidates(entry).abilities for e in a.ability.effects]


EXPECTED: dict[str, str] = {
    "cabaretti ascendancy": (
        "if_else(Condition::Is(top_of_library(&you(), 1), Filter::Types(Types::CREATURE.union(Types::PLANESWALKER))), &sequence(&[may(you(), &sequence(&[reveal(top_of_library(&you(), 1)), return_to_hand(top_of_library(&you(), 1))])), if_then(Condition::Not(&Condition::Did), &may(you(), &put_into_library(top_of_library(&you(), 1), LibraryPosition::Bottom)))]), &may(you(), &put_into_library(top_of_library(&you(), 1), LibraryPosition::Bottom)))"
    ),
    "deadbridge chant": (
        "sequence(&[choose_at_random(cards_in(Zone::Graveyard, &you(), Filter::Any)), if_else(Condition::Is(those(), Filter::Types(Types::CREATURE)), &put_onto_battlefield(&PutOnto { objects: those(), under: None, tapped: false, linked: false, attacking: None, counters: &[], changed: &[], attacking_if: None, counters_if: None }), &return_to_hand(those()))])"
    ),
    "dredge the mire": (
        "sequence(&[for_each_player(each_opponent(), &choose(that_player(), cards_in(Zone::Graveyard, &Players::ThatPlayer, creature()), Prompt::new(Purpose::Choose).most(1))), put_onto_battlefield(&PutOnto { objects: those(), under: Some(you()), tapped: false, linked: false, attacking: None, counters: &[], changed: &[], attacking_if: None, counters_if: None })])"
    ),
    "herald's horn": (
        "if_then(Condition::Is(top_of_library(&you(), 1), Filter::All(&[Filter::Types(Types::CREATURE), Filter::Chosen(ChosenKind::CreatureType)])), &may(you(), &sequence(&[reveal(top_of_library(&you(), 1)), return_to_hand(top_of_library(&you(), 1))])))"
    ),
    "lurking predators": (
        "if_else(Condition::Is(top_of_library(&you(), 1), Filter::Types(Types::CREATURE)), &put_onto_battlefield(&PutOnto { objects: top_of_library(&you(), 1), under: None, tapped: false, linked: false, attacking: None, counters: &[], changed: &[], attacking_if: None, counters_if: None }), &may(you(), &put_into_library(top_of_library(&you(), 1), LibraryPosition::Bottom)))"
    ),
    "visions": (
        "sequence(&[look_at(you(), top_of_library(&target_player(), 5)), may(you(), &shuffle(target_player()))])"
    ),
}
CASES: list[tuple[str, str]] = list(EXPECTED.items())
NEIGHBOURS = (
    ("lurking predators", "Bottom"),
    ("dredge the mire", "Opponents"),
    ("herald's horn", "IsChosenCreatureType"),
)


@pytest.mark.parametrize(("card", "expression"), CASES)
def test_the_shape_is_drafted_exactly(card: str, expression: str) -> None:
    assert expression in effects(CARDS[card])


@pytest.mark.parametrize(("card", "found"), NEIGHBOURS)
def test_a_neighbouring_shape_is_refused(card: str, found: str) -> None:
    text = json.dumps(CARDS[card])
    assert f'"{found}"' in text
    entry = cast(Json, json.loads(text.replace(f'"{found}"', '"NoSuchKind"')))
    assert candidates(entry).rejected
    assert EXPECTED[card] not in effects(entry)
