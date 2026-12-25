"""Readers for `unless_pay`, "[effect] unless [a player] [pays a cost]", on a spell, an
activated ability or a trigger's effect: `Effect::Unless`.

A trigger's own `unless_pay` is moved onto its `execute` (`triggers` call `on_execute`),
so both places are read here.

Only a payer and a cost that the engine can charge as the instruction is reached are read
(`vellum_rules`' `unless_instruction`): mana, generic mana by an amount, life, one
discarded card, one sacrificed permanent and one tapped permanent, paid by one player
(`vellum_card`'s `resolution_cost` refuses any other cost). Phase's words for the cost are not trusted: the ability's Oracle text
must say "unless [this player] [this cost]" with nothing more or less, since Phase drops
words from costs.
"""

from __future__ import annotations

import re
from typing import cast

from ..amounts import amount
from ..build import Build, Link
from ..cost_words import accepts
from ..costs import CHOSEN_USE, chosen_filter, mana_cost
from ..node import Json, Node, Unsupported, fixed, node_kind, number, tag
from ..registry import ABILITY_FIELDS, TARGETS, TRIGGER_FIELDS, Wrapper

# How the Oracle text names each payer, and whether its verb is bare ("you pay").
CONTROLLER_WORDS = r"(?:its|that (?:creature|spell|permanent)'s) controller"
PAYER_WORDS: dict[str, tuple[str, bool]] = {
    "Controller": ("you", True),
    "ParentTargetController": (CONTROLLER_WORDS, False),
    "DefendingPlayer": ("defending player", False),
    "Player": ("(?:that player|they)", False),
    "ScopedPlayer": ("(?:that player|they)", False),
    "TriggeringPlayer": ("(?:that player|they)", False),
    "EventTargetController": ("(?:that player|they)", False),
}
# Payers that the reader of the same target tag names.
READ_AS_TARGET = ("TriggeringPlayer", "EventTargetController")
CHOICE = r"(?: of (?:your|their) choice)?"
END = r"(?=\.(?:\s|$)|$)"


def reject(kind: str, reason: str) -> Unsupported:
    return Unsupported(f"{kind}: {reason}", kind)


class Wording:
    """The "unless [payer] [cost]" of an ability's Oracle text."""

    def __init__(self, description: str, payer: str) -> None:
        self.description: str = description
        subject, bare = PAYER_WORDS[payer]
        self.subject: str = subject
        self.bare: bool = bare

    def phrase(self, verb: str) -> str:
        """The words between the payer's `verb` and the end of the sentence."""
        form = verb if self.bare else f"(?:{verb}s|{verb})"
        found = re.search(
            rf"\bunless {self.subject} {form} (?P<phrase>[^.]+?){CHOICE}{END}",
            self.description,
            re.IGNORECASE,
        )
        if found is None:
            raise reject(
                "unless_pay@wording", f"the text does not say who would {verb}"
            )
        return found["phrase"]

    def says(self, verb: str, words: str) -> None:
        if self.phrase(verb).lower() != words.lower():
            raise reject("unless_pay@wording", f"the text does not say {verb} {words}")


def payer(value: object, build: Build, description: str) -> str:
    """The `Players` expression of the payer, once the instruction's targets are known."""
    kind = tag(value)
    if kind in READ_AS_TARGET:
        node = Node(value, "unless_pay.payer")
        node.take("type")
        players = TARGETS.reader(str(kind))(node, build, None).players
        node.finish()
        if not players:
            raise reject(f"unless_pay.payer:{kind}", "no one player")
        return players
    if kind == "Controller":
        return "you()"
    if kind == "DefendingPlayer":
        return "defending_player()"
    if kind == "ScopedPlayer":
        return "that_player()"
    if kind == "ParentTargetController":
        if len(build.targets) != 1 or build.targets[0].startswith(
            ("TargetSpec::player", "TargetSpec::opponent", "TargetSpec::any_target")
        ):
            raise reject("unless_pay.payer:ParentTargetController", "no one object")
        spec = build.parent_target()
        return "its_controller()" if spec == 0 else f"controller_of(nth_target({spec}))"
    players = [
        index
        for index, spec in enumerate(build.targets)
        if spec in ("TargetSpec::player()", "TargetSpec::opponent()")
    ]
    if len(players) != 1:
        raise reject("unless_pay.payer:Player", "no one target player")
    return "target_player()" if players[0] == 0 else f"nth_target_player({players[0]})"


def mana(node: Node, build: Build, words: Wording) -> str | None:
    cost = mana_cost(node.take("cost"))
    found = re.fullmatch(r'mana\("(.+)"\)', cost)
    if found is None:
        raise reject("unless_pay.cost:Mana", "no mana to pay")
    words.says("pay", found[1])
    return cost


def mana_amount(node: Node, build: Build, words: Wording) -> tuple[str, str]:
    """A mana cost that an amount sizes: "{X}", "{X}, where X is ..." or "{1} for each
    ...". Returns the constructor's kind and its argument."""
    quantity = node.take("quantity")
    phrase = words.phrase("pay")
    if phrase == "{X}":
        if amount(quantity, build) != "Amount::X":
            raise reject("unless_pay.cost.quantity", '"{X}" that is not the cost\'s X')
        return "mana", 'mana("{X}")'
    if not re.fullmatch(r"\{X\}, where X is .+|\{\d+\}.*\bfor each\b.+", phrase):
        raise reject("unless_pay@wording", f"unreadable amount {phrase!r}")
    return "part", f"&CostPart::GenericFor(&{amount(quantity, build)})"


def life(node: Node, build: Build, words: Wording) -> str:
    n = fixed(node.take("amount"), 1, 255)
    words.says("pay", f"{n} life")
    return f"CostPart::Life({n})"


def unrestricted(value: object, dropped: str = "") -> tuple[object, bool]:
    """A cost's filter without "you control", which the payer's choosing already says, and
    without the property `dropped`; and whether it said "you control"."""
    if not isinstance(value, dict):
        return value, False
    result: Json = dict(value)
    yours = result.get("controller") == "You"
    if yours:
        result["controller"] = None
    properties = result.get("properties")
    if dropped and isinstance(properties, list):
        result["properties"] = [p for p in properties if tag(p) != dropped]
    return result, yours


def chosen(
    value: object, build: Build, words: Wording, verb: str, count: int, zone: str | None
) -> str:
    """The `Filter` of the cards or permanents the payer chooses, checked against the text."""
    tail = frozenset({"you", "they", "control", "controls"})
    if verb == "tap":
        value, _ = unrestricted(value, "Untapped")
        tail |= {"untapped"}
    else:
        value, _ = unrestricted(value)
    members: list[tuple[set[str], set[str], set[str]]] = []
    code, other, _ = chosen_filter(
        value, build, verb, count, zone, "unless cost", tail, members
    )
    if other:
        raise reject(f"unless_pay.cost:{verb.title()}.another", '"another" is not paid')
    ((nouns, extra, subtypes),) = members
    phrase = words.phrase(verb)
    if not accepts(phrase, count, nouns, extra, subtypes, other):
        raise reject("unless_pay@wording", f"the text does not say {verb} {phrase!r}")
    return code


def one(value: object, cost: str) -> None:
    """Rejects a cost of several cards or permanents, which the engine cannot charge."""
    if value != 1:
        raise reject(f"unless_pay.cost:{cost}.count", "only one is paid")


def sacrifice(node: Node, build: Build, words: Wording) -> str:
    one(number(node.take("count"), 1, 255), "Sacrifice")
    code = chosen(node.take("target"), build, words, "sacrifice", 1, None)
    return f"CostPart::sacrifice({code})"


def discard(node: Node, build: Build, words: Wording) -> str:
    one(fixed(node.take("count"), 1, 255), "Discard")
    node.expect("self_ref", False)
    if node.take("random", False):
        raise reject("unless_pay.cost:Discard.random", "a discard is chosen")
    filter_node = node.take("filter")
    if filter_node is None:
        words.says("discard", "a card")
        return "CostPart::discard(Filter::Any)"
    code = chosen(filter_node, build, words, "discard", 1, "Hand")
    return f"CostPart::discard({code})"


def tap_creatures(node: Node, build: Build, words: Wording) -> str:
    # `shapes` has written a plain count requirement as `count`.
    one(number(node.take("count"), 1, 255), "TapCreatures")
    code = chosen(node.take("filter"), build, words, "tap", 1, None)
    build.uses.add(CHOSEN_USE)
    return (
        "CostPart::Chosen(CostAction::Tap, Chosen { zone: Zone::Battlefield, "
        f"filter: {code}, other: false, measure: Measure::Count(1) }})"
    )


def unless_pay(value: object, build: Build, link: Link) -> Wrapper:
    node = Node(value, "unless_pay")
    who: object = node.take("payer")
    cost_node = node.take("cost")
    node.finish()
    kind = tag(who)
    if kind not in PAYER_WORDS:
        raise Unsupported(
            f"unless_pay.payer: unsupported {kind!r}",
            node_kind("unless_pay.payer", kind),
        )
    raw = cast(Json, link.raw)
    if (kind == "ScopedPlayer") != bool(raw.get("player_scope")):
        raise reject("unless_pay.payer:scope", "the payer and the players differ")
    if raw.get("optional"):
        raise reject("unless_pay@optional", "a payment beside a choice")
    description: str = build.description
    if link.next is not None and re.search(
        r"(?: and |, then )[^.]*\bunless\b", description, re.IGNORECASE
    ):
        raise reject("unless_pay@chain", "one payment for several instructions")
    words = Wording(description, str(kind))
    cost = Node(cost_node, "unless_pay.cost")
    cost_kind = cost.take("type")
    mana_expr: str = ""
    part: str = ""
    if cost_kind in ("Mana", "Fixed"):
        mana_expr = str(mana(cost, build, words))
    elif cost_kind == "ManaDynamic":
        form, expression = mana_amount(cost, build, words)
        if form == "mana":
            mana_expr = expression
        else:
            part = f"Cost::part({expression})"
    elif cost_kind == "PayLife":
        part = f"Cost::of_parts(&[{life(cost, build, words)}])"
    elif cost_kind in ("Sacrifice", "Discard", "TapCreatures"):
        reader = {
            "Sacrifice": sacrifice,
            "Discard": discard,
            "TapCreatures": tap_creatures,
        }[cost_kind]
        part = f"Cost::of_parts(&[{reader(cost, build, words)}])"
    else:
        raise Unsupported(
            f"unless_pay.cost: the engine cannot charge {cost_kind!r}",
            node_kind("unless_pay.cost", cost_kind),
        )
    cost.finish()

    def wrap(expression: str) -> str:
        player = payer(who, build, description)
        if mana_expr:
            return f"unless_pays(&{expression}, {player}, {mana_expr})"
        return f"unless(&{expression}, {player}, {part})"

    return wrap


# "When this creature enters, sacrifice it unless ...": only a permanent that enters by
# itself makes "it" the permanent with the ability.
IT_IS_THIS: re.Pattern[str] = re.compile(
    r"^When(?:ever)? (?:~|this [\w -]+) enters(?: the battlefield)?, sacrifice it unless "
)


def on_execute(
    node: Node, execute: dict[str, object], build: Build
) -> tuple[dict[str, object], str]:
    """A trigger's `unless_pay` moved onto its `execute`, which `unless_pay` reads, and the
    `Build.unless_pay` mark for a "sacrifice it" that Phase gave no object."""
    value = node.take("unless_pay")
    if value is None:
        return execute, ""
    if execute.get("unless_pay") is not None or execute.get("sub_ability") is not None:
        raise reject("trigger.unless_pay@chain", "one payment for several instructions")
    mark = "this" if IT_IS_THIS.match(build.description) else ""
    return {**execute, "unless_pay": value}, mark


ABILITY_FIELDS.register("unless_pay", unless_pay)
TRIGGER_FIELDS.register("unless_pay", on_execute)
