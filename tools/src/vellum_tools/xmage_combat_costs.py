"""The costs to attack and to block that XMage asks about, one yes or no at a time.

XMage asks whether to pay such a cost once for each attacker or blocker and each permanent that
makes one, then pays it from the sources it chooses. A cost of a creature's own, to return a permanent or
to tap another creature, it asks about as that creature is declared, and then asks which one.
"""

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

TAP_COST = "tap-cost"
OWN_TAP_COST: re.Pattern[str] = re.compile(
    r"^[^.\n]* can't attack or block unless you tap an untapped creature you control",
    re.I | re.M,
)

ATTACK_COST: re.Pattern[str] = re.compile(
    r"can't attack you( or planeswalkers you control)? unless their controller pays",
    re.I,
)
# "... unless their controller pays {X} ..., where X is the number of basic land types among lands you
# control.": XMage asks for nothing while that player controls no such land.
DOMAIN_COST: re.Pattern[str] = re.compile(
    r"unless their controller pays \{X\}[^.]*, "
    r"where X is the number of basic land types among lands you control",
    re.I,
)
BASIC_LANDS: frozenset[str] = frozenset(
    {"Plains", "Island", "Swamp", "Mountain", "Forest"}
)
# "Each creature with one or more counters on it can't attack you ...", asked of those alone.
COUNTER_COST: re.Pattern[str] = re.compile(
    r"with one or more counters on it can't attack you( or planeswalkers you control)? "
    r"unless its controller pays",
    re.I,
)
# "Creatures can't attack planeswalkers you control unless ...": attacking you is free.
WALKER_COST: re.Pattern[str] = re.compile(
    r"can't attack planeswalkers you control unless their controller pays", re.I
)
# "Until your next turn, creatures can't attack you ...", said by a resolved ability and not by the
# permanent, so it is owed only once the ability has resolved.
LASTING_COST: re.Pattern[str] = re.compile(
    r"until your next turn, creatures can't attack you( or planeswalkers you control)? "
    r"unless their controller pays",
    re.I,
)
# "This turn, creatures can't attack unless ...", which a resolved ability asks of every attacker,
# whomever it attacks.
TURN_COST: re.Pattern[str] = re.compile(
    r"this turn, creatures can't attack unless their controller pays", re.I
)
ACTIVATED: re.Pattern[str] = re.compile(r'^[^:."\n]+: ')
WHILE_UNTAPPED: re.Pattern[str] = re.compile(
    r"as long as this creature is untapped, creatures can't attack", re.I
)
BLOCK_COST: re.Pattern[str] = re.compile(
    r"as long as this creature is attacking, creatures can't block unless their controller pays",
    re.I,
)
# "{X}{R}: This turn, creatures can't block unless their controller pays {X} for each ...".
BLOCK_COST_THIS_TURN: re.Pattern[str] = re.compile(
    r"^[^:\"\n]*\{X\}[^:\"\n]*: this turn, creatures can't block unless their controller pays \{X\}",
    re.I | re.M,
)
COMBAT_COST_ON: re.Pattern[str] = re.compile(
    r"enchanted creature can't attack or block unless its controller pays", re.I
)
# The same of attacking alone, so blocking with the creature is free.
ATTACK_COST_ON: re.Pattern[str] = re.compile(
    r"enchanted creature can't attack unless its controller pays", re.I
)
# Said by a permanent of the attacking player, of each creature that blocks theirs.
BLOCK_COST_AGAINST_YOURS: re.Pattern[str] = re.compile(
    r"creatures can't block creatures you control unless their controller pays", re.I
)
GRANTED_COMBAT_COST: re.Pattern[str] = re.compile(
    r'target creature gains "This creature can\'t attack or block unless its '
    r"controller pays",
    re.I,
)
OWN_COMBAT_COST: re.Pattern[str] = re.compile(
    r"^[^.\n]* can't attack or block unless you pay \{", re.I | re.M
)


def attack_costs(
    oracle: Mapping[str, str],
    battlefield: Sequence[Json],
    planeswalker: bool,
    counters: bool = False,
) -> int:
    """How many permanents of `battlefield`, the defending player's at the start, make attacking
    them cost something, as "Creatures can't attack you unless their controller pays {2} for each
    creature they control that's attacking you." does. For an attacked `planeswalker` of theirs,
    how many name those too. An attacker with `counters` owes those that ask for them too.
    """
    count = 0
    for permanent in battlefield:
        text = oracle.get(cast(str, permanent["card"]), "")
        text = LASTING_COST.sub("", text)
        cost = ATTACK_COST.search(text)
        if cost is None and counters:
            cost = COUNTER_COST.search(text)
        if planeswalker and WALKER_COST.search(text):
            count += 1
            continue
        if cost is None or (planeswalker and cost.group(1) is None):
            continue
        if permanent.get("tapped") and WHILE_UNTAPPED.search(text):
            continue
        if DOMAIN_COST.search(text) and not any(
            other["card"] in BASIC_LANDS for other in battlefield
        ):
            continue
        count += 1
    return count


def lasting_attack_costs(
    oracle: Mapping[str, str],
    actions: Sequence[Json],
    turns: Sequence[int],
    seats: int,
    turn: int,
    seat: int,
    planeswalker: bool,
) -> int:
    """How many abilities that the player in `seat` activated, or that triggered as a permanent they
    cast entered, make attacking them cost something on `turn`, as "Until your next turn, creatures
    can't attack you unless their controller pays {2}" does. For an attacked `planeswalker` of
    theirs, how many name those too. `turns` has the turn of each of `actions`, and each of the
    `seats` players takes one turn a round, so such a cost lasts for a round. An activated ability
    is found by its place among the lines of its card's text, each of which is one ability.
    """
    count = 0
    for action, made in zip(actions, turns):
        kind = action.get("action")
        if (
            kind not in ("Activate", "Cast")
            or action.get("player") != seat
            or turn - made >= seats
        ):
            continue
        lines = oracle.get(cast(str, action.get("card", "")), "").split("\n")
        if kind == "Activate":
            index = cast(Json, action["ability"]).get("Own")
            said = lines[index : index + 1] if isinstance(index, int) else []
        else:
            said = [line for line in lines if not ACTIVATED.match(line)]
        for line in said:
            cost = LASTING_COST.search(line)
            if cost is not None and not (planeswalker and cost.group(1) is None):
                count += 1
    return count


def block_costs(oracle: Mapping[str, str], attackers: Sequence[str]) -> int:
    """How many of the creatures attacking make blocking cost something."""
    return sum(1 for card in attackers if BLOCK_COST.search(oracle.get(card, "")))


def block_costs_this_turn(
    oracle: Mapping[str, str],
    actions: Sequence[Json],
    turns: Sequence[int],
    turn: int,
) -> int:
    """How many abilities activated on `turn` make each block cost {X} until the turn ends, as
    War Cadence's does. XMage asks nothing for an X of 0. `turns` has the turn of each of
    `actions`."""
    count = 0
    for i, action in enumerate(actions):
        if (
            action.get("action") != "Activate"
            or turns[i] != turn
            or not BLOCK_COST_THIS_TURN.search(
                oracle.get(cast(str, action.get("card", "")), "")
            )
        ):
            continue
        answer = actions[i + 1] if i + 1 < len(actions) else {}
        if answer.get("kind") != "X":
            raise Unsupported("the X of a cost to block that the scenario doesn't say")
        count += cast(Json, answer["pick"]).get("n") != 0
    return count


def returns_to_attack(oracle: Mapping[str, str], attacker: str) -> bool:
    """Whether `attacker` can't attack unless its controller returns a permanent, as "This
    creature can't attack unless you return an enchantment you control to its owner's hand."
    says."""
    return OWN_ATTACK_COST.search(oracle.get(attacker, "")) is not None


def next_paid(
    actions: Sequence[Json],
    questions: Sequence[tuple[int, str, str | None, Sequence[Json]]],
    taken: set[int],
    cost: str = RETURN_COST,
    declaring: str = "DeclareAttackers",
) -> Json | None:
    """The next permanent that pays the `cost` of an attack or a block, which Vellum asks for once
    every creature is declared. `questions` has the turn, step, purpose and unasked answers of each of
    `actions`. The answer goes into `taken`, so that nothing else queues it."""
    turn = questions[0][0] if questions else 0
    for i, (at, step, purpose, forced) in enumerate(questions):
        for answer in forced:
            if answer.get("purpose") == cost and id(answer) not in taken:
                taken.add(id(answer))
                return answer
        if at != turn or i >= len(actions):
            return None
        if (
            (step, purpose) == (declaring, cost)
            and actions[i].get("action") == "Answer"
            and id(actions[i]) not in taken
        ):
            taken.add(id(actions[i]))
            return actions[i]
    return None


def turn_costs(
    oracle: Mapping[str, str],
    actions: Sequence[Json],
    turns: Sequence[int],
    turn: int,
) -> int:
    """How many abilities activated on `turn` make every attack cost something until it ends, as "This
    turn, creatures can't attack unless their controller pays {X}" does. `turns` has the turn of
    each of `actions`."""
    return sum(
        1
        for action, made in zip(actions, turns)
        if action.get("action") == "Activate"
        and made == turn
        and TURN_COST.search(oracle.get(cast(str, action.get("card", "")), ""))
    )


def tap_for_combat(
    export: Exporter,
    oracle: Mapping[str, str],
    p: Position,
    who: str,
    card: str,
    declaring: str,
    taxed: bool,
) -> None:
    """Answers XMage's questions of whether to tap a creature so that `card` attacks or blocks, and
    which. `taxed` says that it costs mana too."""
    if not OWN_TAP_COST.search(oracle.get(card, "")):
        return
    if taxed:
        raise Unsupported(
            "a mana cost beside a creature tapped to attack or block, whose order XMage asks"
        )
    questions = [
        (t.turn, t.step, t.purpose, t.forced) for t in export.trace[export.index :]
    ]
    paid = next_paid(
        export.actions[export.index :], questions, export.taken, TAP_COST, declaring
    )
    if paid is None:
        raise Unsupported("a creature tapped to attack or block that the trace lacks")
    tapped = cast(str, cast(Json, paid["pick"])["card"])
    export.emit(f"setChoice({who}, true);")
    export.emit(return_cost_choice(who, p.object_name(tapped)))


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
    paid = next_paid(export.actions[export.index :], questions, export.taken)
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


def enchanted_by(
    actions: Sequence[Json], forced: Sequence[Sequence[Json]], cast_at: int
) -> str:
    """The card that the Aura cast, or ability activated, at `cast_at` of `actions` targets, whether the scenario
    answered or Vellum chose the only target. `forced` has the unasked answers that came before
    each of `actions`."""
    for i in range(cast_at + 1, len(forced)):
        answers = [*forced[i], *actions[i : i + 1]]
        for answer in answers:
            if answer.get("kind") == "Target":
                return cast(str, cast(Json, answer["pick"]).get("card", ""))
        if i < len(actions) and actions[i].get("action") not in ("Answer", "Assert"):
            break
    raise Unsupported("the target of an Aura that the trace lacks")


def attached_combat_costs(
    oracle: Mapping[str, str],
    actions: Sequence[Json],
    forced: Sequence[Sequence[Json]],
    creature: str,
    cost: re.Pattern[str] = COMBAT_COST_ON,
) -> int:
    """How many Auras cast in `actions` make attacking or blocking with `creature` cost something,
    as "Enchanted creature can't attack or block unless its controller pays {3}." does, or whose
    text `cost` finds.
    """
    return sum(
        1
        for i, action in enumerate(actions)
        if action.get("action") == "Cast"
        and cost.search(oracle.get(cast(str, action.get("card", "")), ""))
        and enchanted_by(actions, forced, i) == creature
    )


def granted_combat_costs(
    oracle: Mapping[str, str],
    actions: Sequence[Json],
    forced: Sequence[Sequence[Json]],
    turns: Sequence[int],
    turn: int,
    creature: str,
) -> int:
    """How many abilities activated on `turn` give `creature` a cost to attack or block until
    the turn ends, as Whipgrass Entangler's does. `turns` has the turn of each of `actions`.
    """
    return sum(
        1
        for i, action in enumerate(actions)
        if action.get("action") == "Activate"
        and turns[i] == turn
        and GRANTED_COMBAT_COST.search(
            oracle.get(cast(str, action.get("card", "")), "")
        )
        and enchanted_by(actions, forced, i) == creature
    )


def costs_on(export: Exporter, oracle: Mapping[str, str], creature: str) -> int:
    """How many Auras cast so far, abilities activated this turn and abilities of its own make
    attacking or blocking with `creature` cost something."""
    seen = export.trace[: export.index + 1]
    forced = [t.forced for t in seen]
    before = export.actions[: export.index]
    own = own_combat_costs(oracle, creature)
    turns = [t.turn for t in seen]
    granted = granted_combat_costs(
        oracle, before, forced, turns, turns[-1] if turns else 0, creature
    )
    return own + granted + attached_combat_costs(oracle, before, forced, creature)


def own_combat_costs(oracle: Mapping[str, str], creature: str) -> int:
    """How many mana costs `creature` has to be attacked or blocked with, as "This creature can't
    attack or block unless you pay {2}." is."""
    return len(OWN_COMBAT_COST.findall(oracle.get(creature, "")))


def starts_with_counters(players: Sequence[Json], seat: int, creature: str) -> bool:
    """Whether a player other than the one in `seat` starts with a `creature` that has counters."""
    return any(
        permanent["card"] == creature and permanent.get("counters") is not None
        for other, player in enumerate(players)
        if other != seat
        for permanent in cast(list[Json], player.get("battlefield", []))
    )


def costs_to_attack(
    export: Exporter,
    oracle: Mapping[str, str],
    seat: int,
    planeswalker: bool,
    creature: str,
) -> int:
    """How many costs XMage asks about for `creature` attacking the player in `seat`, or a
    `planeswalker` they control."""
    players = cast(list[Json], export.setup.get("players", []))
    field = players[seat].get("battlefield", []) if seat < len(players) else []
    counters = starts_with_counters(players, seat, creature)
    costs = attack_costs(oracle, cast(list[Json], field), planeswalker, counters)
    seen = export.trace[: export.index + 1]
    turns = [position.turn for position in seen]
    costs += lasting_attack_costs(
        oracle,
        export.actions[: export.index],
        turns,
        max(len(players), 2),
        turns[-1] if turns else 0,
        seat,
        planeswalker,
    )
    costs += attached_combat_costs(
        oracle,
        export.actions[: export.index],
        [position.forced for position in seen],
        creature,
        ATTACK_COST_ON,
    )
    costs += turn_costs(
        oracle, export.actions[: export.index], turns, turns[-1] if turns else 0
    )
    return costs + costs_on(export, oracle, creature)


def costs_against(
    oracle: Mapping[str, str],
    players: Sequence[Json],
    actions: Sequence[Json],
    blocking: int,
) -> int:
    """How many permanents that the opponents of the player in seat `blocking` start with, or cast
    in `actions`, make each creature blocking theirs cost something, as "Nonblue creatures can't
    block creatures you control unless their controller pays 1 life for each blocking creature they
    control." does."""
    theirs = [
        cast(str, permanent["card"])
        for seat, player in enumerate(players)
        if seat != blocking
        for permanent in cast(list[Json], player.get("battlefield", []))
    ]
    theirs += [
        cast(str, action.get("card", ""))
        for action in actions
        if action.get("action") == "Cast" and action.get("player") != blocking
    ]
    return sum(
        1 for card in theirs if BLOCK_COST_AGAINST_YOURS.search(oracle.get(card, ""))
    )


def costs_to_block(
    export: Exporter,
    oracle: Mapping[str, str],
    attackers: Sequence[str],
    creature: str,
    seat: int,
) -> int:
    """How many costs XMage asks about for `creature` of the player in `seat` blocking one of
    `attackers`."""
    players = cast(list[Json], export.setup.get("players", []))
    against = costs_against(oracle, players, export.actions[: export.index], seat)
    turns = [position.turn for position in export.trace[: export.index + 1]]
    taxes = block_costs_this_turn(
        oracle,
        export.actions[: export.index],
        turns,
        turns[-1] if turns else 0,
    )
    every = block_costs(oracle, attackers) + taxes
    return every + against + costs_on(export, oracle, creature)
