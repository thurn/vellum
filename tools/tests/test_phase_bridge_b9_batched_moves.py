"""The `ChangesZoneAll` trigger reader (`bridge/b9_batched_moves.py`), fed Phase's own JSON
for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import triggered

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b9-batched-moves.json"
)
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(name: str, **changes: object) -> tuple[str, Build]:
    """The builder of the card's `ChangesZoneAll` trigger, with its build."""
    entry = copy.deepcopy(CARDS[name])
    triggers = cast(list[Json], entry["triggers"])
    node = next(t for t in triggers if t["mode"] == "ChangesZoneAll")
    text = render_diff.strip_reminder_text(
        str(entry["oracle_text"]), render_diff.Context((str(entry["name"]),))
    )
    build = Build(oracle_lines=text.splitlines(), card_type=entry["card_type"])
    return triggered({**node, **changes}, build).builder, build


@pytest.mark.parametrize(
    ("name", "trigger"),
    [
        (
            "simic slaw",
            "Trigger::of(vellum_card::TriggerEvent::Dies, "
            "vellum_card::Subject::A(Filter::Types(Types::CREATURE))).batched()",
        ),
        (
            "titania, voice of gaea",
            "Trigger::of(vellum_card::TriggerEvent::PutIntoGraveyard { from: None }, "
            "vellum_card::Subject::A(Filter::Types(Types::LAND)))"
            ".whose(Players::You).batched()",
        ),
    ],
)
def test_one_or_more_is_batched(name: str, trigger: str) -> None:
    assert read(name)[0] == f"Ability::triggered(&const {{ {trigger} }})"


def test_a_filtered_subject_is_batched() -> None:
    builder, build = read("vengeful townsfolk")

    assert builder == "Ability::triggered(&TRIGGER_0)"
    assert build.statics == [
        "const TRIGGER_0: Trigger = Trigger::of(vellum_card::TriggerEvent::Dies, "
        "vellum_card::Subject::Another(Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You)]))).batched();"
    ]


@pytest.mark.parametrize(
    ("name", "kind"),
    [
        ("ark of hunger", "trigger:ChangesZoneAll.zones:Graveyard>None"),
        ("quintorius, history chaser", "trigger:ChangesZoneAll.zones:Graveyard>None"),
        ("wan shi tong, all-knowing", "trigger:ChangesZoneAll.zones:None>Library"),
        ("hedge shredder", "trigger.ChangesZoneAll.moved:ParentTarget"),
        ("voracious brood", "trigger.ChangesZoneAll.moved:EventContextAmount"),
        ("the skullspore nexus", "trigger.ChangesZoneAll.moved:TrackedSet"),
    ],
)
def test_what_a_batched_trigger_cannot_say_is_rejected(name: str, kind: str) -> None:
    with pytest.raises(Unsupported) as raised:
        read(name)

    assert raised.value.node_kind == kind


def test_words_that_say_more_than_the_event_are_rejected() -> None:
    words = (
        "Whenever one or more land cards are put into your graveyard from anywhere "
        "for the first time each turn, you gain 2 life."
    )

    with pytest.raises(Unsupported) as raised:
        read("titania, voice of gaea", description=words)

    assert raised.value.node_kind == (
        "trigger:ChangesZoneAll.put_into_graveyard.wording"
    )
