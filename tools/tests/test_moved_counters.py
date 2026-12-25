"""How many counters of each kind a "move one or more counters" ability moves, as the oracles ask."""

from vellum_tools import moved_counters
from vellum_tools.card_facts import Json

CHARGE: list[object] = [11, "Charge"]
PLUS: list[object] = [65, "PlusOne"]


class FakeCards:
    """The facts of one card whose second ability moves counters a player chooses."""

    def ability_card(self, card: str, ability: Json) -> tuple[str, str, int]:
        ((how, index),) = ability.items()
        return card, how, index  # type: ignore[return-value]

    def ability(self, card: str, how: str, index: int) -> Json:
        kind = "MoveSomeCounters" if index == 1 else "MoveOneOfEachMissingCounter"
        return {"instructions": [{"kind": "Sequence"}, {"kind": kind}]}


def activate(index: int) -> Json:
    return {"action": "Activate", "card": "River", "ability": {"Own": index}}


def pick(pick: Json) -> Json:
    return {"action": "Answer", "player": 0, "pick": pick}


def number(n: int) -> Json:
    return pick({"pick": "Number", "n": n})


def asking(*kinds: list[object]) -> Json:
    return {"purpose": "remove-counter-kind", "counter_kinds": list(kinds)}


PRIORITY: Json = {"kind": "Priority"}
RESOLVE: Json = {"action": "Resolve"}
ON_STACK: Json = {"kind": "Priority", "stack": [{"name": "River", "spell": False}]}
ASSERT: Json = {"action": "Assert"}


def moved(actions: list[Json], trace: list[Json]) -> object:
    return moved_counters.moved(FakeCards(), actions, trace, 1)  # type: ignore[arg-type]


def test_each_kind_on_the_source_has_its_number_and_a_kind_left_has_none() -> None:
    actions = [activate(1), RESOLVE, number(11), number(11), pick({"pick": "Done"})]
    both = asking(CHARGE, PLUS)
    trace = [PRIORITY, ON_STACK, both, both, asking(PLUS)]
    assert moved(actions, trace) == [("Charge", 2), ("PlusOne", 0)]


def test_the_first_counter_of_a_source_with_one_kind_is_never_asked_about() -> None:
    actions = [activate(1), RESOLVE, number(11), pick({"pick": "Done"})]
    trace = [PRIORITY, ON_STACK, asking(CHARGE), asking(CHARGE)]
    assert moved(actions, trace) == [(None, 2)]


def test_a_single_counter_moves_without_a_question() -> None:
    put: Json = {"kind": "Priority", "counters": [{"card": "Bear", "count": 1}]}
    assert moved([activate(1), RESOLVE, ASSERT], [PRIORITY, ON_STACK, put]) == [
        (None, 1)
    ]


def test_nothing_is_asked_where_no_counter_moved_or_another_ability_resolved() -> None:
    put: Json = {"kind": "Priority", "counters": [{"card": "River", "count": 1}]}
    assert moved([activate(1), RESOLVE, ASSERT], [PRIORITY, ON_STACK, PRIORITY]) is None
    assert moved([activate(0), RESOLVE, ASSERT], [PRIORITY, ON_STACK, put]) is None


def test_xmage_sorts_the_kinds_by_its_own_names() -> None:
    names = [moved_counters.xmage_name(k) for k in ("PlusOne", "FirstStrike", "Charge")]
    assert names == ["+1/+1", "first strike", "charge"]
