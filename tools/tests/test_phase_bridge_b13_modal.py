"""Phase's `modal` on a triggered or activated ability: "At the beginning of your upkeep,
choose one —"."""

import copy
import json
from pathlib import Path
from typing import Any

from vellum_tools import draft

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-modal.json"
CARDS: dict[str, dict[str, Any]] = json.loads(FIXTURE.read_text())


def drafted(
    name: str, entry: dict[str, Any] | None = None, text: str = ""
) -> draft.Draft:
    """The draft of the card from its Phase entry, with `text` as its Oracle text."""
    entry = copy.deepcopy(entry or CARDS[name])
    text = text or entry["oracle_text"]
    entry["oracle_text"] = text
    face = {"name": name, "oracle_text": text, "type_line": "Artifact"}
    record: dict[str, object] = {"name": name, "layout": "normal", "faces": [face]}
    return draft.compose(record, entry, lambda: (), audit=False)


def kinds(result: draft.Draft) -> set[str]:
    assert not result.complete
    return {clause.node_kind for clause in result.unresolved if clause.node_kind}


def refused(name: str, text: str) -> None:
    """No clause matches, and nothing is drafted: the header or lines differ."""
    result = drafted(name, text=text)
    assert not result.complete
    assert not result.expression


def target(kind: str) -> str:
    return f"&[TargetSpec::one(TargetKind::Permanent, {kind})]"


ARTIFACT = "Filter::Types(Types::ARTIFACT)"
CREATURE = "Filter::Types(Types::CREATURE)"


def test_a_trigger_chooses_one_of_its_modes() -> None:
    result = drafted("Energy Chamber")
    assert result.complete
    creature = target(f"Filter::All(&[{ARTIFACT}, {CREATURE}])")
    other = target(f"Filter::All(&[{ARTIFACT}, Filter::Not(&{CREATURE})])")
    assert (
        "Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))"
        ".choosing(&Modal::choose_one(&["
        f"Mode::new(&add_counters(target(), CounterKind::PlusOne, 1), {creature}), "
        f"Mode::new(&add_counters(target(), CounterKind::Charge, 1), {other})])),"
    ) in result.expression


def test_named_modes_of_one_or_both_keep_their_names() -> None:
    result = drafted("Flash Thompson, Spider-Fan")
    assert result.complete
    creature = "&[TargetSpec::creature()]).costed(ManaCost::NONE, Some("
    assert (
        "Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose("
        "ModeCount::range(1, 2), &["
        f'Mode::new(&Effect::Tap(target()), {creature}"Heckle")), '
        f'Mode::new(&Effect::Untap(target()), {creature}"Hero Worship"))])),'
    ) in result.expression


def test_an_activated_ability_chooses_its_modes_after_its_cost() -> None:
    result = drafted("Cankerbloom")
    assert result.complete
    destroy = "Mode::new(&destroy(target()), "
    enchantment = target("Filter::Types(Types::ENCHANTMENT)")
    assert (
        'Ability::activated_modal(Cost::of(mana("{1}"), '
        "&[CostPart::SACRIFICE]), &Modal::choose_one(&["
        f"{destroy}{target(ARTIFACT)}), {destroy}{enchantment}), "
        "Mode::new(&Effect::Proliferate, &[])])),"
    ) in result.expression


def test_a_choice_of_a_mode_not_yet_chosen() -> None:
    result = drafted("Three Bowls of Porridge")
    assert result.complete
    assert "&Modal::choose(ModeCount::ONE_UNCHOSEN, &[" in result.expression


def test_a_header_that_says_another_count_than_the_data_is_rejected() -> None:
    entry = CARDS["Energy Chamber"]
    text = entry["oracle_text"].replace("choose one —", "choose one or both —")
    assert kinds(drafted("Energy Chamber", text=text)) == {"modal.header"}


def test_lines_that_differ_from_the_modes_are_rejected() -> None:
    whole = CARDS["Energy Chamber"]["oracle_text"]
    header, first, second = whole.split("\n")
    refused("Energy Chamber", "\n".join([header, second, first]))
    refused("Energy Chamber", f"{whole}\n• Draw a card.")


def test_a_choice_limited_to_each_turn_is_rejected() -> None:
    entry = copy.deepcopy(CARDS["Three Bowls of Porridge"])
    modal = entry["abilities"][0]["modal"]
    modal["constraints"] = [{"type": "NoRepeatThisTurn"}]
    assert kinds(drafted("Three Bowls of Porridge", entry)) == {"modal.constraints"}


def test_another_chooser_is_rejected() -> None:
    entry = copy.deepcopy(CARDS["Energy Chamber"])
    entry["triggers"][0]["execute"]["modal"]["chooser"] = {"type": "Opponent"}
    assert kinds(drafted("Energy Chamber", entry)) == {"modal.chooser"}
