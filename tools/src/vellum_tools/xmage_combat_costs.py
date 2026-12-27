"""The costs to attack and to block that XMage asks about, one yes or no at a time.

XMage asks whether to pay such a cost once for each attacker or blocker and each permanent that
makes one, then pays it from the sources it chooses. A cost of an attacker's own, to return a permanent, it
asks about as that creature is declared, and then asks which one."""

import re
from collections.abc import Mapping, Sequence
from typing import TYPE_CHECKING, cast

from .card_facts import Json, Unsupported
from .xmage_java import return_cost_choice

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position

RETURN_COST = "return-to-hand-cost"
OWN_ATTACK_COST: re.Pattern[str] = re.compile(
    r"^(?:This creature|[^.\n]*) can't attack unless you return an? [^.\n]* you control to its "
    r"owner's hand",
    re.I | re.M,
)

ATTACK_COST: re.Pattern[str] = re.compile(
    r"can't attack you( or planeswalkers you control)? unless their controller pays",
    re.I,
)
WHILE_UNTAPPED: re.Pattern[str] = re.compile(
    r"as long as this creature is untapped, creatures can't attack", re.I
)
BLOCK_COST: re.Pattern[str] = re.compile(
    r"as long as this creature is attacking, creatures can't block unless their controller pays",
    re.I,
)
OWN_MANA_COST: re.Pattern[str] = re.compile(
    r"^[^.\n]* can't attack or block unless you pay \{", re.I | re.M
)


def own_mana_costs(oracle: Mapping[str, str], creature: str) -> int:
    """How many mana costs `creature` has to be attacked or blocked with, as "This creature can't
    attack or block unless you pay {2}." is. XMage asks about each as the creature is declared.
    """
    return len(OWN_MANA_COST.findall(oracle.get(creature, "")))


def attack_costs(
    oracle: Mapping[str, str],
    battlefield: Sequence[Json],
    planeswalker: bool,
    attacker: str = "",
) -> int:
    """How many permanents of `battlefield`, the defending player's at the start, make attacking
    them cost something, as "Creatures can't attack you unless their controller pays {2} for each
    creature they control that's attacking you." does. For an attacked `planeswalker` of theirs,
    how many name those too. The costs that `attacker` has of its own count with them.
    """
    count = own_mana_costs(oracle, attacker)
    for permanent in battlefield:
        text = oracle.get(cast(str, permanent["card"]), "")
        cost = ATTACK_COST.search(text)
        if cost is None or (planeswalker and cost.group(1) is None):
            continue
        if permanent.get("tapped") and WHILE_UNTAPPED.search(text):
            continue
        count += 1
    return count


def block_costs(
    oracle: Mapping[str, str], attackers: Sequence[str], blocker: str = ""
) -> int:
    """How many of the creatures attacking make blocking cost something, with the costs that
    `blocker` has of its own."""
    each = sum(1 for card in attackers if BLOCK_COST.search(oracle.get(card, "")))
    return each + own_mana_costs(oracle, blocker)


def returns_to_attack(oracle: Mapping[str, str], attacker: str) -> bool:
    """Whether `attacker` can't attack unless its controller returns a permanent, as "This
    creature can't attack unless you return an enchantment you control to its owner's hand."
    says."""
    return OWN_ATTACK_COST.search(oracle.get(attacker, "")) is not None


def next_return(
    actions: Sequence[Json],
    questions: Sequence[tuple[int, str, str | None, Sequence[Json]]],
    taken: set[int],
) -> Json | None:
    """The next permanent returned to pay for an attack, which Vellum asks for once every
    attacker is declared. `questions` has the turn, step, purpose and unasked answers of each of
    `actions`. The answer goes into `taken`, so that nothing else queues it."""
    turn = questions[0][0] if questions else 0
    for i, (at, step, purpose, forced) in enumerate(questions):
        for answer in forced:
            if answer.get("purpose") == RETURN_COST and id(answer) not in taken:
                taken.add(id(answer))
                return answer
        if at != turn or i >= len(actions):
            return None
        if (
            (step, purpose) == ("DeclareAttackers", RETURN_COST)
            and actions[i].get("action") == "Answer"
            and id(actions[i]) not in taken
        ):
            taken.add(id(actions[i]))
            return actions[i]
    return None


def return_to_attack(
    export: Exporter,
    oracle: Mapping[str, str],
    p: Position,
    who: str,
    card: str,
    taxed: bool,
) -> None:
    """Answers XMage's questions of whether to return a permanent so that `card` attacks, and
    which. `taxed` says that attacking costs mana too."""
    if not returns_to_attack(oracle, card):
        return
    if taxed:
        raise Unsupported(
            "a mana cost to attack beside a returned permanent, whose order XMage asks"
        )
    questions = [
        (t.turn, t.step, t.purpose, t.forced) for t in export.trace[export.index :]
    ]
    paid = next_return(export.actions[export.index :], questions, export.taken)
    if paid is None:
        raise Unsupported("a permanent returned to attack that the trace lacks")
    returned = cast(str, cast(Json, paid["pick"])["card"])
    answers = [*export.actions, *(f for t in export.trace for f in t.forced)]
    if any(
        a.get("kind") == "Attacker"
        and cast(Json, a.get("pick", {})).get("card") == returned
        for a in answers
    ):
        raise Unsupported(
            "an attacker returned to pay for another: XMage pays as each one is declared"
        )
    name = p.object_name(returned)
    export.emit(f"setChoice({who}, true);")
    export.emit(return_cost_choice(who, name))
