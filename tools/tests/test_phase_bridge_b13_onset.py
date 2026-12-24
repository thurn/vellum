"""Phase's `instruction_join` and `entry_onset` (`bridge/b13_onset.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-onset.json"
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


def test_joined_returns_are_one_instruction() -> None:
    assert ability("churning eddy").endswith(
        ".effect(&return_to_hand(Objects::And(&target(), &nth_target(1))))"
    )


def test_an_effect_with_nothing_entering_before_it_is_unchanged() -> None:
    assert ability("disappear") == (
        'Ability::activated(Cost::mana(mana("{U}"))).effect('
        "&return_to_hand(Objects::And(&Objects::AttachedTo, &this())))"
    )


def test_joined_counters_stay_two_instructions() -> None:
    assert trigger("ich-tekik, salvage splicer", 1).count("add_counters(") == 2


def test_an_effect_that_starts_as_a_token_enters_is_refused() -> None:
    # The counter has an "unless" payment of its own to read, so start at the token.
    entry, build = entry_of("abstruse interference")
    token = cast(dict[str, object], node_of(entry, "abilities", 0)["sub_ability"])
    grant = dict(cast(dict[str, object], token["sub_ability"]))
    grant.pop("sub_link", None)
    node = {**token, "sub_ability": grant}
    node.pop("sub_link", None)
    static = copy.deepcopy(grant)
    static["effect"]["static_abilities"][0]["modifications"] = [  # type: ignore[index]
        {"type": "NoSuchKind"}
    ]
    node = {**node, "sub_ability": static}
    with pytest.raises(Unsupported) as raised:
        phase_draft.ability(node, build)
    assert raised.value.node_kind == "ability.entry_onset@entering"
