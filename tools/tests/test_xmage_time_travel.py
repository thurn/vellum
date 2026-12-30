"""The two lists of objects that XMage's time travel asks for, from Vellum's picks."""

from types import SimpleNamespace

import pytest

from vellum_tools import xmage_time_travel
from vellum_tools.card_facts import Json

DONE: Json = {"pick": "Done"}
SKIP = "setChoice(playerA, TestPlayer.CHOICE_SKIP);"


def answer(purpose: str, pick: Json) -> tuple[Json, str]:
    return {"action": "Answer", "player": 0, "pick": pick}, purpose


def picks(*names: str) -> list[tuple[Json, str]]:
    return [answer("time-travel", {"pick": "Object", "card": n}) for n in names]


def directions(*puts: bool) -> list[tuple[Json, str]]:
    return [
        answer("put-or-remove-counter", {"pick": "Yes" if put else "No"})
        for put in puts
    ]


def chosen(name: str) -> str:
    return f'setChoice(playerA, "{name}");'


@pytest.mark.parametrize(
    ("answers", "expected"),
    [
        # Nothing is left to choose, so XMage ends each list itself.
        (picks("A") + directions(True), [chosen("A")]),
        (picks("A") + directions(False), [SKIP, chosen("A")]),
        (
            picks("A", "B") + directions(False, True),
            [chosen("B"), SKIP, chosen("A")],
        ),
        # An object was left out, so both lists have to be ended.
        ([answer("time-travel", DONE)], [SKIP, SKIP]),
        (
            picks("A", "B") + [answer("time-travel", DONE)] + directions(True, False),
            [chosen("A"), SKIP, chosen("B"), SKIP],
        ),
    ],
)
def test_the_answers_become_one_list_of_each_direction(
    answers: list[tuple[Json, str]], expected: list[str]
) -> None:
    following = answer("may", {"pick": "Yes"})
    script = [*answers, following]
    emitted: list[str] = []
    actions = [action for action, _ in script]
    trace = [SimpleNamespace(purpose=purpose, object_name=str) for _, purpose in script]
    taken: set[int] = set()
    exporter = SimpleNamespace(
        actions=actions,
        trace=trace,
        index=0,
        taken=taken,
        emit=emitted.append,
        player=lambda _: "playerA",
    )
    queued = [
        xmage_time_travel.queue(exporter, action, position)  # type: ignore[arg-type]
        for action, position in zip(actions, trace)
    ]
    assert emitted == expected
    assert queued == [True] + [False] * (len(script) - 1)
    assert taken == {id(action) for action, _ in answers}
