"""How the exporters script forms, counters and color sets."""

from types import SimpleNamespace
from typing import cast

import pytest

from vellum_tools import oracle_choices, xmage_choices
from vellum_tools.card_facts import Json, Unsupported
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_trace import Position

SHIFTER = (
    "Devoid\nAs this creature enters, it becomes your choice of a 3/3 creature with flying, "
    "a 2/5 creature with vigilance, or a 0/12 creature with defender."
)
SLITH = (
    "Menace\nWhenever this creature deals combat damage to a player, put a +1/+1 counter on it. "
    "When you do, you may remove a counter from another target permanent or opponent."
)
CLAY = (
    "As this creature enters, it becomes your choice of a 3/3 artifact creature, a 2/2 artifact "
    "creature with flying, or a 1/6 Wall artifact creature with defender in addition to its "
    "other types."
)
ORACLE: dict[str, str] = {
    "Shifter": SHIFTER,
    "Slith": SLITH,
    "Act": "Remove three counters from target creature.",
}
ENERGY: list[object] = [68, "Energy"]
RAD: list[object] = [73, "Rad"]


def position(source: str, kinds: list[list[object]]) -> Json:
    return {"stack": [{"name": source}], "counter_kinds": kinds}


def xmage_position(source: str, kinds: list[list[object]]) -> Position:
    p = Position.__new__(Position)
    p.stack = [{"name": source}]
    p.counter_kinds = kinds
    return p


@pytest.mark.parametrize(
    ("n", "phrase"),
    [
        (0, '"a 3/3 creature with flying"'),
        (1, '"a 2/5 creature with vigilance"'),
        (2, '"a 0/12 creature with defender"'),
    ],
)
def test_xmage_is_told_a_form_in_the_words_of_the_card(n: int, phrase: str) -> None:
    p = xmage_position("Shifter", [])
    pick: Json = {"pick": "Number", "n": n}
    assert oracle_choices.xmage_choice(ORACLE, "form", pick, p) == phrase


@pytest.mark.parametrize(
    ("pick", "answer"),
    [({"pick": "Number", "n": 68}, "true"), ({"pick": "Done"}, "false")],
)
def test_xmage_is_told_whether_to_remove_the_only_kind(pick: Json, answer: str) -> None:
    p = xmage_position("Slith", [ENERGY])
    assert oracle_choices.xmage_choice(ORACLE, "remove-counter-kind", pick, p) == answer


@pytest.mark.parametrize(
    ("source", "kinds"), [("Slith", [ENERGY, RAD]), ("Act", [ENERGY])]
)
def test_xmage_cannot_be_told_one_of_several_kinds_or_a_count(
    source: str, kinds: list[list[object]]
) -> None:
    pick: Json = {"pick": "Number", "n": 68}
    with pytest.raises(Unsupported):
        oracle_choices.xmage_choice(
            ORACLE, "remove-counter-kind", pick, xmage_position(source, kinds)
        )


def test_another_purpose_is_answered_elsewhere() -> None:
    p = xmage_position("Slith", [])
    assert oracle_choices.xmage_choice(ORACLE, "learn", {"pick": "Done"}, p) is None


def test_forge_is_asked_the_kind_only_for_one_counter_that_may_stay() -> None:
    purpose = "remove-counter-kind"
    slith = position("Slith", [ENERGY])
    assert oracle_choices.forge_purpose(ORACLE, purpose, slith) == "remove-one-counter"
    act = position("Act", [ENERGY])
    assert oracle_choices.forge_purpose(ORACLE, purpose, act) == purpose
    assert oracle_choices.forge_purpose(ORACLE, "learn", slith) == "learn"


def test_forge_is_given_the_name_of_the_kind() -> None:
    step: Json = {
        "purpose": "remove-one-counter",
        "pick": {"pick": "Number", "n": 68},
    }
    oracle_choices.name_counter(step, position("Slith", [ENERGY, RAD]))
    assert step["pick"] == {"pick": "Number", "n": 68, "counter": "ENERGY"}
    done: Json = {"purpose": "remove-one-counter", "pick": {"pick": "Done"}}
    oracle_choices.name_counter(done, position("Slith", [ENERGY]))
    assert done["pick"] == {"pick": "Done"}


def test_xmage_is_told_a_form_without_the_subtype_it_adds() -> None:
    assert oracle_choices.forms({"Clay": CLAY}) == [
        "a 3/3 artifact creature",
        "a 2/2 artifact creature with flying",
        "a 1/6 artifact creature with defender",
    ]


@pytest.mark.parametrize("colors", [[], [3], [3, 0, 2], [4, 2, 0, 3, 1]])
def test_forge_gets_one_color_set(colors: list[int]) -> None:
    picks: list[Json] = []
    for color in colors:
        picks.append({"pick": "Number", "n": color})
    if len(colors) < 5:
        picks.append({"pick": "Done"})
    steps: list[Json] = []
    for i, pick in enumerate(picks):
        steps.append(
            {
                "op": "answer",
                "player": 0,
                "purpose": "color-set",
                "kind": "ChooseObject" if i == 0 and colors else "ChooseUpTo",
                "pick": pick,
            }
        )
    next_choice: Json = {
        "op": "answer",
        "player": 0,
        "purpose": "color",
        "kind": "ChooseObject",
        "pick": {"pick": "Number", "n": 1},
    }
    assert oracle_choices.forge_color_sets([*steps, next_choice]) == [
        {**steps[0], "pick": {"pick": "Colors", "colors": colors}},
        next_choice,
    ]


@pytest.mark.parametrize(
    ("picks", "choices"),
    [
        ([3], ['"Red"', "false"]),
        ([3, 0, 2], ['"Red"', "true", '"White"', "true", '"Black"', "false"]),
        (
            [0, 1, 2, 3, 4],
            [
                '"White"',
                "true",
                '"Blue"',
                "true",
                '"Black"',
                "true",
                '"Red"',
                "true",
                '"Green"',
            ],
        ),
    ],
)
def test_xmage_queues_each_color_and_whether_to_choose_another(
    picks: list[int], choices: list[str]
) -> None:
    source = "Color Changer"
    oracle = {source: "Target creature becomes the color or colors of your choice."}
    answers: list[Json] = []
    for i, color in enumerate(picks):
        answers.append(
            {
                "action": "Answer",
                "kind": "ChooseObject" if i == 0 else "ChooseUpTo",
                "player": 0,
                "pick": {"pick": "Number", "n": color},
            }
        )
    if len(picks) < 5:
        answers.append(
            {
                "action": "Answer",
                "kind": "ChooseUpTo",
                "player": 0,
                "pick": {"pick": "Done"},
            }
        )
    trace = [xmage_position(source, []) for _ in answers]
    for i, p in enumerate(trace):
        p.kind = "ChooseObject" if i == 0 else "ChooseUpTo"
        p.purpose = "color"
    lines: list[str] = []
    taken: set[int] = set()
    exporter = cast(
        Exporter,
        SimpleNamespace(
            actions=answers,
            trace=trace,
            index=0,
            faces=SimpleNamespace(oracle=oracle),
            emit=lines.append,
            taken=taken,
        ),
    )
    assert xmage_choices.xmage_color_set(
        exporter, "playerA", answers[0], trace[0], source
    )
    assert lines == [f"setChoice(playerA, {choice});" for choice in choices]
    assert taken == {id(answer) for answer in answers[1:]}


def test_xmage_is_told_the_permanent_whose_permission_is_used() -> None:
    p = xmage_position("Slith", [])
    pick: Json = {"pick": "Card", "card": "Sun's Herald"}
    told = oracle_choices.xmage_choice(ORACLE, "play-permission", pick, p)
    assert told == '"Sun\'s Herald"'
    with pytest.raises(Unsupported):
        oracle_choices.xmage_choice(ORACLE, "play-permission", {"pick": "Done"}, p)
