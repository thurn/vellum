"""Phase's `modal` with a range of choices: "Choose one or both" and "Choose one or more"."""

import json
from pathlib import Path

import pytest

from vellum_tools import draft, phase_draft

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b1-mode-range.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def read(card: str) -> list[tuple[str, phase_draft.Ability]]:
    """What the card's `modal` field drafts to, with its modes as `phase_candidates`
    hands them over."""
    entry = CARDS[card]
    abilities = phase_draft.items(entry["abilities"])
    modes = draft.modal_modes(entry["modal"], abilities)
    assert modes == set(range(len(abilities)))
    value = {**entry["modal"], "modes": [abilities[i] for i in sorted(modes)]}  # type: ignore[dict-item]
    build = phase_draft.Build(oracle_lines=str(entry["oracle_text"]).splitlines())
    return phase_draft.card.read("modal", value, build)


def rejected(card: str) -> str:
    with pytest.raises(phase_draft.Unsupported) as raised:
        read(card)
    return raised.value.node_kind


def destroy(types: str) -> str:
    return (
        "Mode::new(&destroy(target()), "
        f"&[TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::{types}))])"
    )


def test_one_or_both_drafts_a_range_of_one_to_two() -> None:
    [(text, ability)] = read("Vandalize")
    assert text == (
        "Choose one or both —\n• Destroy target artifact.\n• Destroy target land."
    )
    assert ability.expression() == (
        "Ability::modal(&Modal { tiered: false, choose: ModeCount::range(1, 2), "
        "repeat: false, extra: None, "
        f"modes: &[{destroy('ARTIFACT')}, {destroy('LAND')}], spree: false }})"
    )


def test_one_or_more_drafts_a_range_of_one_to_every_mode() -> None:
    [(text, ability)] = read("Rain of Thorns")
    assert text.startswith("Choose one or more —\n• Destroy target artifact.\n")
    assert ability.expression() == (
        "Ability::modal(&Modal { tiered: false, choose: ModeCount::range(1, 3), "
        "repeat: false, extra: None, modes: "
        f"&[{destroy('ARTIFACT')}, {destroy('ENCHANTMENT')}, {destroy('LAND')}], "
        "spree: false })"
    )


def test_a_range_reads_the_moves_of_each_permanent_in_its_modes() -> None:
    # Farewell's modes exile all of one type, and all graveyards.
    [(_, ability)] = read("Farewell")
    assert (
        "exile(permanents(Filter::Types(Types::ENCHANTMENT)))" in ability.expression()
    )
    assert "exile(Objects::All { zone: Zone::Graveyard, filter: Filter::Any })" in (
        ability.expression()
    )


def test_a_range_reads_the_targets_of_its_modes() -> None:
    [(_, ability)] = read("Overwhelming Surge")
    assert "Filter::Not(&Filter::Types(Types::CREATURE))" in ability.expression()


def test_a_conditional_extra_pick_is_rejected() -> None:
    # "Choose one. If you descended this turn, you may choose both instead.": Phase reads
    # it as one to two modes.
    assert rejected("Molten Collapse") == "modal:conditional-extra"


def test_more_than_four_modes_is_rejected() -> None:
    assert rejected("Casualties of War") == "modal:max_choices>4"
