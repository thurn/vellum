"""Reveals of a hand (`bridge/b15_reveal_hand.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-reveal-hand.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(copy.deepcopy(entry), oracle, context, set())


def effects(entry: Json) -> list[str]:
    return [e for a in candidates(entry).abilities for e in a.ability.effects]


EXPECTED: dict[str, str] = {
    "baleful stare": (
        "sequence(&[reveal(hand_of(&target_player())), Effect::Draw { player: you(), count: Amount::Count(&cards_in(Zone::Hand, &target_player(), Filter::AnyOf(&[Filter::Subtype(Subtype::Mountain), Filter::Colors(Colors::RED)]))) }])"
    ),
    "ignite memories": (
        "sequence(&[choose_at_random(hand_of(&target_player())), reveal(those()), Effect::DealDamage { to: Recipients::Players(target_player()), amount: Amount::ManaValue(those()) }])"
    ),
    "kitesail freebooter": (
        "sequence(&[reveal(hand_of(&target_player())), choose(you(), cards_in(Zone::Hand, &target_player(), Filter::All(&[Filter::Not(&Filter::Types(Types::CREATURE)), Filter::Not(&Filter::Types(Types::LAND))])), Prompt::new(Purpose::Choose).most(1)), exile_until_this_leaves(those())])"
    ),
    "never happened": (
        "sequence(&[reveal(hand_of(&target_player())), choose(you(), Objects::And(&cards_in(Zone::Graveyard, &target_player(), nonland()), &cards_in(Zone::Hand, &target_player(), nonland())), Prompt::new(Purpose::Choose).most(1)), exile(those())])"
    ),
    "port inspector": ("may(you(), &look_at(you(), hand_of(&defending_player())))"),
    "silent-blade oni": (
        "sequence(&[look_at(you(), hand_of(&that_player())), may_cast_free(you(), hand_of(&that_player()))])"
    ),
    "sin collector": (
        "sequence(&[reveal(hand_of(&target_player())), choose(you(), cards_in(Zone::Hand, &target_player(), Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)])), Prompt::new(Purpose::Choose).most(1)), exile(those())])"
    ),
    "thought distortion": (
        "sequence(&[reveal(hand_of(&target_player())), exile(Objects::And(&cards_in(Zone::Hand, &target_player(), Filter::Not(&Filter::Types(Types::CREATURE.union(Types::LAND)))), &cards_in(Zone::Graveyard, &target_player(), Filter::Not(&Filter::Types(Types::CREATURE.union(Types::LAND))))))])"
    ),
}
CASES: list[tuple[str, str]] = list(EXPECTED.items())
NEIGHBOURS = (
    ("sin collector", "Sorcery"),
    ("ignite memories", "Demonstrative"),
    ("kitesail freebooter", "UntilHostLeavesPlay"),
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
