from collections.abc import Mapping

import pytest

from vellum_tools.card_store import STORE, Json, Kind, face_errors, line


def record(kind: Kind, name: str, layout: str, *faces: Mapping[str, object]) -> bytes:
    return line(kind, name, {"layout": layout, "faces": faces})


def test_every_stored_face_has_consistent_characteristics() -> None:
    with STORE.open("rb") as lines:
        assert face_errors(lines) == []


@pytest.mark.parametrize(
    ("change", "field"),
    [
        ({"mana_cost": "{1}"}, "mana cost"),
        ({"type_line": "Sorcery"}, "type line"),
        ({"colors": ["G"]}, "colors"),
        ({"oracle_text": "Draw two cards."}, "rules text"),
    ],
)
def test_printings_with_the_same_face_name_must_agree(change: Json, field: str) -> None:
    shared: Json = {
        "name": "Shared Face",
        "mana_cost": "",
        "type_line": "Instant",
        "colors": [],
        "oracle_text": "Draw a card.",
    }
    lines = [
        record("card", "Shared Face", "normal", shared),
        record("printing", "set/1", "normal", shared | change),
    ]
    assert face_errors(lines) == [
        f"printing:set/1 and card:Shared Face: Shared Face differs in {field}"
    ]


def test_shared_faces_can_differ_in_reminder_text_and_token_characteristics() -> None:
    shared: Json = {"name": "Shared Face", "colors": [], "oracle_text": "Flying"}
    reminded = shared | {"oracle_text": "Flying (This creature can fly.)"}
    token = shared | {"colors": ["B"], "type_line": "Token Creature"}
    assert (
        face_errors(
            [
                record("token", "Shared Face", "token", token),
                record("card", "Shared Face", "normal", shared),
                record("printing", "set/1", "normal", reminded),
            ]
        )
        == []
    )


def test_face_colors_follow_printed_exceptions() -> None:
    devoid: Json = {
        "name": "Colorless Spell",
        "mana_cost": "{2}{B}",
        "colors": [],
        "oracle_text": "Devoid (This card has no color.)",
    }
    lines = [
        record("card", "Colorless Spell", "normal", devoid),
        record(
            "card",
            "Colored Land",
            "normal",
            {"name": "Colored Land", "colors": ["G"], "color_indicator": ["G"]},
        ),
        record(
            "card",
            "Front // Flipped",
            "flip",
            {"name": "Front", "mana_cost": "{2/W}{U/P}", "colors": ["U", "W"]},
            {"name": "Flipped", "mana_cost": "", "colors": ["W", "U"]},
        ),
        record(
            "card",
            "All Colors",
            "normal",
            {
                "name": "All Colors",
                "mana_cost": "{3}",
                "colors": ["W", "U", "B", "R", "G"],
                "oracle_text": "All Colors is all colors.",
            },
        ),
    ]
    assert face_errors(lines) == []
