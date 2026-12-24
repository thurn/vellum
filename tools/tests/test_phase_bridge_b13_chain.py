"""A condition or a "you may" over several instructions (`bridge/b13_chain.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-chain.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def entry_of(card: str) -> tuple[dict[str, object], Build]:
    """The card's Phase entry, adapted from the pinned release as the drafter adapts it."""
    raw = copy.deepcopy(CARDS[card])
    text = str(raw["oracle_text"])
    context = render_diff.context_of(card, [card])
    lines = render_diff.strip_reminder_text(text, context).splitlines()
    entry = shapes.card(raw, lines, context)
    return entry, Build(oracle_lines=text.split("\n"), card_type=entry["card_type"])


def node_of(entry: dict[str, object], field: str, index: int) -> dict[str, object]:
    return cast(list[dict[str, object]], entry[field])[index]


def ability(card: str, index: int = 0, **changes: object) -> str:
    entry, build = entry_of(card)
    node = {**node_of(entry, "abilities", index), **changes}
    return phase_draft.ability(node, build).expression()


def trigger(card: str, index: int = 0) -> str:
    entry, build = entry_of(card)
    drafted = phase_draft.triggers.read(node_of(entry, "triggers", index), build)
    assert len(drafted) == 1
    return drafted[0].expression()


def refused(node_kind: str, card: str, field: str, **changes: object) -> None:
    """Drafting the card's first `field` node with `changes` raises `node_kind`."""
    entry, build = entry_of(card)
    node = {**node_of(entry, field, 0), **changes}
    with pytest.raises(Unsupported) as raised:
        if field == "abilities":
            phase_draft.ability(node, build)
        else:
            phase_draft.triggers.read(node, build)
    assert raised.value.node_kind == node_kind


def test_the_last_sentence_covers_every_link_after_it() -> None:
    assert trigger("eye of jace") == (
        "Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect("
        "&sequence(&[surveil(you(), 1), if_then(Condition::Compare(Amount::Count("
        "&graveyard_of(&Players::You)), Comparison::AtLeast, Amount::Fixed(7)), "
        "&sequence(&[sacrifice(this()), Effect::DealDamage { to: Recipients::Players("
        "each_opponent()), amount: Amount::Fixed(2) }, gain_life(you(), 2)]))]))"
    )


def test_a_may_sentence_covers_its_instructions() -> None:
    assert trigger("felidar guardian").endswith(
        ".effect(&may(you(), &sequence(&[exile(target()), put_onto_battlefield("
        "&PutOnto { objects: those(), under: None, tapped: false, linked: false, "
        "attacking: None, counters: None })])))"
    )


def test_links_with_their_own_conditions_cover_themselves() -> None:
    assert ability("firespout").startswith(
        'Ability::spell().effect(&sequence(&[if_then(Condition::SpentMana(mana("{R}")), '
    )


def test_that_creature_of_a_dies_trigger_is_the_one_that_died() -> None:
    assert (
        "if_then(Condition::Is(Objects::TriggeredOn, Filter::Subtype("
        "Subtype::Villain)), &draw(you(), 1))"
    ) in trigger("venom, eddie brock")


def test_it_after_a_conditional_instruction_is_still_the_target() -> None:
    drafted = trigger("teyo, diamondblade mage")
    assert drafted.count("Condition::Is(Objects::Target(SpecIx::new(0)), ") == 2
    assert "those()" not in drafted


def test_an_alternative_replaces_the_instruction_before_it() -> None:
    assert (
        "&if_else(Condition::Is(Objects::Target(SpecIx::new(0)), Filter::Subtype("
        "Subtype::Human)), &add_counters(target(), CounterKind::PlusOne, 2), "
        "&add_counters(target(), CounterKind::PlusOne, 1)))"
    ) in trigger("elder cathar")


def test_a_condition_followed_by_another_sentence_is_refused() -> None:
    execute = copy.deepcopy(node_of(entry_of("eye of jace")[0], "triggers", 0))
    drafted = cast(dict[str, object], execute["execute"])
    link = cast(dict[str, object], drafted["sub_ability"])
    cast(dict[str, object], link["sub_ability"])["condition"] = None
    text = str(execute["description"]) + " Draw a card."
    entry, build = entry_of("eye of jace")
    with pytest.raises(Unsupported) as raised:
        phase_draft.triggers.read({**execute, "description": text}, build)
    assert raised.value.node_kind == "sub_ability.condition@chain"
