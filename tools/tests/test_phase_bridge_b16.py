"""Forwarded and parent targets (`bridge/b16_forward.py`, `b16_parent.py` and
`b16_sacrifice.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b16.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))
SPELLS: frozenset[str] = frozenset(
    {"silence the believers", "practiced offense", "curious herd"}
)


def candidates(card: str, entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    spell = card in SPELLS
    context = render_diff.context_of(name, [name], spell)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), spell)
    return draft.phase_candidates(copy.deepcopy(entry), oracle, context, set())


def said(card: str) -> str:
    """Every effect of the card's abilities, in order."""
    read = candidates(card, CARDS[card])
    assert [clause.node_kind for clause in read.rejected] == []
    return " ".join(
        effect for each in read.abilities for effect in each.ability.effects
    )


@pytest.mark.parametrize(
    ("card", "effect"),
    (
        (
            "assaultron dominator",
            "add_counter_of_choice(that_card(), &[CounterKind::PlusOne, "
            "CounterKind::FirstStrike, CounterKind::Trample])",
        ),
        (
            "walking sponge",
            "modify_by_choice(target(), &[Modification::LoseKeywords(Keywords::FLYING), "
            "Modification::LoseKeywords(Keywords::FIRST_STRIKE), "
            "Modification::LoseKeywords(Keywords::TRAMPLE)], Duration::EndOfTurn)",
        ),
        (
            "shaper parasite",
            "modify_by_choice(target(), &[Modification::ModifyPt(2, -2), "
            "Modification::ModifyPt(-2, 2)], Duration::EndOfTurn)",
        ),
        (
            "vedalken anatomist",
            "may(you(), &if_else(Condition::Is(target(), Filter::Tapped), "
            "&Effect::Untap(target()), &Effect::Tap(target())))",
        ),
        (
            "silence the believers",
            "exile(Objects::And(&target(), &permanents(Filter::All(&["
            "Filter::Subtype(Subtype::Aura), Filter::AttachedTo(&target())]))))",
        ),
        (
            "u.s.s. defiant, mirror migrant",
            "phase_out(Objects::And(&this(), &target()))",
        ),
        ("curious herd", "Filter::Whose(&target_player())"),
        ("wellspring", "Effect::Untap(Objects::AttachedTo)"),
        ("leyline phantom", "return_to_hand(this())"),
        ("pyre zombie", "return_to_hand(this())"),
        ("ashling, the extinguisher", "sacrifice(target())"),
        ("practiced offense", "modify_by_choice(nth_target(1), "),
    ),
)
def test_the_readers_say_the_vocabulary(card: str, effect: str) -> None:
    assert effect in said(card)


@pytest.mark.parametrize(
    "card",
    (
        "assaultron dominator",
        "walking sponge",
        "shaper parasite",
        "silence the believers",
        "leyline phantom",
        "ashling, the extinguisher",
    ),
)
def test_a_text_that_does_not_say_the_shape_is_refused(card: str) -> None:
    """A node is read only where the sentence says it, because Phase drops clauses."""
    entry = copy.deepcopy(CARDS[card])
    wording = {
        "assaultron dominator": ("your choice of", "one of"),
        "walking sponge": ("your choice of", "one of"),
        "shaper parasite": ("+2/-2 or -2/+2", "+2/-2"),
        "silence the believers": ("any number of", "all"),
        "leyline phantom": ("return it", "return that creature"),
        "ashling, the extinguisher": ("The player sacrifices", "The player exiles"),
    }[card]
    text = json.dumps(entry)
    assert wording[0] in text
    changed = cast(Json, json.loads(text.replace(*wording)))
    assert candidates(card, changed).rejected


def test_a_mass_return_forwards_its_cards() -> None:
    """The chain after it is read as far as the entering effect, which is refused."""
    refused = candidates("supper for spiders", CARDS["supper for spiders"])
    kinds = {clause.node_kind for clause in refused.rejected}
    assert kinds == {"ability.entry_onset@entering"}


def test_a_count_of_cards_in_a_graveyard_is_not_one_of_permanents() -> None:
    assert candidates("wreck hunter", CARDS["wreck hunter"]).rejected
