"""Wordings the drafter keeps, read from the real Phase JSON of cards that have them."""

import copy
import json
from pathlib import Path

from vellum_tools import card_store, render_diff
from vellum_tools.phase_draft import Build, Node, compose, shapes
from vellum_tools.phase_draft.bridge import b5_may_pay
from vellum_tools.phase_draft.node import Json

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-words.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def made(name: str) -> list[Json]:
    with card_store.Store() as store:
        record = store.card(name)
        assert record is not None
        return store.made_by(record)


def trigger(card: str, index: int) -> tuple[dict[str, object], Build]:
    """A trigger as the drafter hands it over, and a build with the card's Oracle lines."""
    context = render_diff.context_of(card, [card])
    lines = render_diff.strip_reminder_text(
        str(CARDS[card]["oracle_text"]), context
    ).splitlines()
    entry = shapes.card(copy.deepcopy(CARDS[card]), lines, context)
    triggers = entry["triggers"]
    assert isinstance(triggers, list)
    found = triggers[index]
    assert isinstance(found, dict)
    build = Build(oracle_lines=lines, card_name=card, made_tokens=lambda: made(card))
    return found, build


def test_if_you_do_is_said_once() -> None:
    value, build = trigger("Draugr's Helm", 0)
    found = b5_may_pay.payment_triggers([Node(value, "trigger")], build)
    assert found is not None
    text = found[1][0].expression()
    assert text.count("if_you_do()") == 1
    assert "Condition::Did" not in text


def test_until_end_of_turn_is_not_this_turn() -> None:
    value, build = trigger("Abbot of Keral Keep", 0)
    execute = value["execute"]
    assert isinstance(execute, dict)
    execute["description"] = build.description = str(value["description"])
    effects = compose.ability(execute, build).effects  # type: ignore[arg-type]
    text = " ".join(effects)
    assert "CastTerms::PLAIN.played())" in text
    assert "worded_this_turn" not in text
