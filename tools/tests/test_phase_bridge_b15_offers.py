"""Offers and "unless" payments (`bridge/b15_offers.py`),
fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-offers.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(
    card: str, field: str, index: int = 0, raw: dict[str, object] | None = None
) -> tuple[str, list[str]]:
    """One ability of `field`, and the delayed or following abilities it lists."""
    raw = copy.deepcopy(raw or CARDS[card])
    name = str(raw["name"])
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(name, [name], False)
    entry = shapes.card(raw, lines, context)
    nodes = cast(list[object], entry[field])
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    if field == "triggers":
        parsed = [phase_draft.Node(nodes[index], "trigger")]
        read = [
            found
            for reader in phase_draft.registry.TRIGGER_LISTS
            if (found := reader(parsed, build)) is not None
        ]
        if read:
            ((_, (drafted,)),) = read
        else:
            (drafted,) = phase_draft.triggers.abilities(nodes[index], build)
    else:
        drafted = phase_draft.compose.ability(nodes[index], build)
    return drafted.expression(), [*build.delayed, *build.following]


def test_the_may_is_inside_what_an_opponent_can_pay_to_stop() -> None:
    drafted, _ = draft("mystic remora", "triggers")
    assert drafted.endswith(
        ".effect(&unless_pays(&may(you(), &draw(you(), 1)), that_player(), "
        'mana("{4}")))'
    )


def test_a_payment_by_the_player_who_cast() -> None:
    drafted, _ = draft("isolation cell", "triggers")
    assert drafted.endswith(
        ".effect(&unless_pays(&lose_life(that_player(), 2), that_player(), "
        'mana("{2}")))'
    )


def test_a_payment_that_the_text_gives_another_player_is_rejected() -> None:
    raw = copy.deepcopy(CARDS["isolation cell"])
    trigger = cast(list[dict[str, object]], raw["triggers"])[0]
    trigger["description"] = str(trigger["description"]).replace(
        "unless they pay", "unless you pay"
    )
    with pytest.raises(Unsupported) as error:
        draft("isolation cell", "triggers", raw=raw)
    assert error.value.node_kind == "unless_pay@wording"


def test_a_later_sentence_is_outside_the_may() -> None:
    drafted, _ = draft("finality", "abilities")
    assert drafted == (
        "Ability::spell().effect(&sequence(&[sequence(&[may_choose(you(), "
        "cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE)), "
        "Prompt::new(Purpose::Choose).most(1)), "
        "add_counters(those(), CounterKind::PlusOne, 2)]), "
        "modify(permanents(Filter::Types(Types::CREATURE)), "
        "&[Modification::ModifyPt(-4, -4)], Duration::EndOfTurn)]))"
    )


def test_a_later_sentence_that_needs_the_choice_stays_refused() -> None:
    with pytest.raises(Unsupported) as error:
        draft("emeria shepherd", "triggers")
    assert error.value.node_kind == "ability.optional"
