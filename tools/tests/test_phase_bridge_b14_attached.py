"""What an instruction attaches (`bridge/b14_attached.py`), fed Phase's own JSON for each
card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-attached.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str, raw: dict[str, object] | None = None) -> str:
    raw = copy.deepcopy(raw or CARDS[card])
    name = str(raw["name"])
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(name, [name], False)
    entry = shapes.card(raw, lines, context)
    node = cast(list[object], entry[field])[0]
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    if field == "triggers":
        return phase_draft.triggers.read(node, build)[-1].expression()
    return phase_draft.compose.ability(node, build).expression()


@pytest.mark.parametrize(
    ("card", "field", "expected"),
    [
        (
            "embercleave",
            "triggers",
            "Ability::triggered(&Trigger::ENTERS).target(&TargetSpec::one(TargetK"
            "ind::Permanent, Filter::All(&[Filter::Types(Types::CREATURE), "
            "Filter::Whose(&Players::You)]))).effect(&attach(this(), target()))",
        ),
        (
            "iron hills stalwart",
            "triggers",
            "Ability::triggered(&Trigger::ENTERS).targeting(&[TargetSpec::one(Tar"
            "getKind::Permanent, "
            "Filter::All(&[Filter::Subtype(Subtype::Equipment), "
            "Filter::Whose(&Players::You)])), "
            "TargetSpec::up_to_one(TargetKind::Permanent, "
            "Filter::All(&[Filter::Types(Types::CREATURE), "
            "Filter::Whose(&Players::You)]))]).effect(&attach(target(), "
            "nth_target(1)))",
        ),
        (
            "magnetic snuffler",
            "triggers",
            "Ability::triggered(&Trigger::ENTERS).target(&TargetSpec::one(TargetK"
            "ind::GraveyardCard, "
            "Filter::All(&[Filter::Subtype(Subtype::Equipment), Filter::Whose(&Pl"
            "ayers::You)]))).effect(&put_onto_attached(&onto_battlefield(target()"
            "), &Filter::OneOf(&this())))",
        ),
        (
            "run out of town",
            "abilities",
            "Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, Filt"
            "er::Not(&Filter::Types(Types::LAND)))).effect(&put_into_library(targ"
            "et(), LibraryPosition::TopOrBottom))",
        ),
        (
            "vulshok battlemaster",
            "triggers",
            "when_enters(&attach(permanents(Filter::Subtype(Subtype::Equipment)),"
            " this()))",
        ),
    ],
)
def test_drafts(card: str, field: str, expected: str) -> None:
    assert draft(card, field) == expected


def test_refuses_an_attachment_the_sentence_does_not_name() -> None:
    raw = copy.deepcopy(CARDS["vulshok battlemaster"])
    raw["oracle_text"] = str(raw["oracle_text"]).replace("all Equipment", "some Auras")
    trigger = cast(list[dict[str, object]], raw["triggers"])[0]
    trigger["description"] = str(trigger["description"]).replace(
        "all Equipment", "some Auras"
    )
    with pytest.raises(Unsupported) as error:
        draft("vulshok battlemaster", "triggers", raw)
    assert error.value.node_kind == "effect.attached"
