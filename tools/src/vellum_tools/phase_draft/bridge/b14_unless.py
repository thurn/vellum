""" "Unless" payments that `Effect::Unless` cannot charge, "any player may", and "up to one
target" on an instruction that makes a token.

`Effect::Unless` charges mana, life, one discard, one sacrifice, one tap or a choice of
them. The other payments are a choice followed by "if you didn't": return a permanent to
its owner's hand (`Effect::Choose` and `Effect::ReturnToHand`), sacrifice several or
"another" (`Effect::MayPay`), discard at random or remove one counter (`Effect::May`).
Each sets `Condition::Did` exactly when the payment was made. A payment that could be made
in part (two counters, milling) is not read, since `Did` would then be set by a part.

"Any player may sacrifice ..." is each of the players in turn order doing so or not, and
"If a player does" asks `Condition::Did` of all of them together. "Any player may have ~
deal damage to them" is not read: `Did` would be unset when the damage is prevented, though
the player did choose it.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Build, Link
from ..cost_words import SUBTYPE, accepts
from ..costs import CHOSEN_USE, chosen_filter
from ..node import Json, Node, Unsupported, fixed, items, number, tag
from ..registry import (
    ABILITY_FIELDS,
    EFFECT_CHOICES,
    TARGET_SETS,
    AbilityFieldReader,
    Reader,
    Wrapper,
)
from ..target_counts import TargetCounts
from .b13_events import counter_kind
from .b13_multi import counted

NOT_DONE = "Condition::Not(&Condition::Did)"
UNTAPPED = "Filter::Not(&Filter::Tapped)"
SENTENCE_END = r"(?=\.(?:\s|$|\")|$)"
RETURN_PHRASE: re.Pattern[str] = re.compile(
    r"\bunless you return (?P<phrase>[^.]+?) to (?:its|their) owner's hand"
    + SENTENCE_END
)
PHRASES: dict[str, re.Pattern[str]] = {
    "sacrifice": re.compile(
        r"\bunless you sacrifice (?P<phrase>[^.]+?)" + SENTENCE_END
    ),
    "random": re.compile(r"\bunless you discard a card at random" + SENTENCE_END),
}
REMOVE_PHRASE: re.Pattern[str] = re.compile(
    r"\bunless you remove an? (?P<counter>[^ ]+) counter from (?:it|~)" + SENTENCE_END
)


def reject(kind: str, reason: str) -> Unsupported:
    return Unsupported(f"{kind}: {reason}", kind)


def excluded_subtype(entry: object) -> str | None:
    """The subtype of a "non-Lair" type filter."""
    if not isinstance(entry, dict) or set(cast(Json, entry)) != {"Non"}:
        return None
    inner = cast(Json, entry)["Non"]
    if not isinstance(inner, dict) or set(cast(Json, inner)) != {"Subtype"}:
        return None
    subtype = cast(Json, inner)["Subtype"]
    if not isinstance(subtype, str) or not SUBTYPE.match(subtype):
        return None
    return subtype


def chosen(
    value: object, build: Build, verb: str, count: int, phrase: str
) -> tuple[str, bool]:
    """The `Filter` of the permanents a payer chooses, "untapped" included, checked against
    the words the Oracle text has for them, and whether they are "another" than the
    permanent with the ability, which the filter does not say."""
    untapped = False
    excluded: list[str] = []
    if isinstance(value, dict):
        fields = dict(cast(Json, value))
        properties = fields.get("properties")
        if isinstance(properties, list):
            kept = [p for p in cast(list[object], properties) if tag(p) != "Untapped"]
            untapped = len(kept) != len(cast(list[object], properties))
            fields["properties"] = kept
        types = fields.get("type_filters")
        if isinstance(types, list):
            nouns_only: list[object] = []
            for entry in cast(list[object], types):
                subtype = excluded_subtype(entry)
                if subtype is None:
                    nouns_only.append(entry)
                else:
                    excluded.append(subtype)
            fields["type_filters"] = nouns_only
        value = fields
    tail = frozenset({"you", "they", "control", "controls"})
    if untapped:
        tail |= {"untapped"}
    members: list[tuple[set[str], set[str], set[str]]] = []
    code, other, _ = chosen_filter(
        value, build, verb, count, None, "unless cost", tail, members
    )
    ((nouns, extra, subtypes),) = members
    for subtype in excluded:
        word = f"non-{subtype} "
        if word.lower() not in phrase.lower():
            raise reject("unless_pay@wording", f"the text does not say {word!r}")
        phrase = re.sub(re.escape(word), "", phrase, flags=re.IGNORECASE)
    said = re.findall(r"[A-Za-z']+", phrase.lower())
    if untapped != ("untapped" in said) or not accepts(
        phrase, count, nouns, extra, subtypes, other
    ):
        raise reject("unless_pay@wording", f"the text does not say {phrase!r}")
    added = [
        f"Filter::Not(&Filter::Subtype(Subtype::{subtype}))" for subtype in excluded
    ]
    # A payment by tapping takes only untapped permanents already.
    if untapped and verb != "tap":
        added.append(UNTAPPED)
    if added:
        code = f"Filter::All(&[{', '.join([code, *added])}])"
    return code, other


def returned(cost: Node, build: Build) -> str:
    """The instructions that offer "return a [permanent] you control to its owner's hand"."""
    fixed_count = cost.take("count")
    if number(fixed_count, 1, 255) != 1:
        raise reject("unless_pay.cost:ReturnToHand.count", "one is chosen")
    found = RETURN_PHRASE.search(build.description)
    if found is None:
        raise reject("unless_pay@wording", "the text does not say who would return")
    value = cost.take("filter")
    if not isinstance(value, dict) or cast(Json, value).get("controller") != "You":
        raise reject("unless_pay.cost:ReturnToHand.filter", "not one you control")
    code, other = chosen(value, build, "return", 1, found["phrase"])
    objects = f"permanents({code})"
    if other:
        objects = f"Objects::Other(&{objects})"
    return (
        f"may_choose(you(), {objects}, "
        "Prompt::new(Purpose::ReturnToHandCost).most(1)"
        ".places(Place::Hand, Place::None)), return_to_hand(those())"
    )


def sacrificed(cost: Node, build: Build) -> str | None:
    """A sacrifice of several permanents, or of "another" one; None for one that
    `Effect::Unless` charges."""
    value = cost.fields.get("target")
    another = isinstance(value, dict) and any(
        tag(p) == "Another" for p in items(cast(Json, value).get("properties", []))
    )
    count = number(cost.fields.get("count"), 1, 255)
    if count == 1 and not another:
        return None
    found = PHRASES["sacrifice"].search(build.description)
    if found is None:
        raise reject("unless_pay@wording", "the text does not say who would sacrifice")
    cost.take("count")
    code, _ = chosen(cost.take("target"), build, "sacrifice", count, found["phrase"])
    if another:
        if count != 1:
            raise reject("unless_pay.cost:Sacrifice.another", "several others")
        part = f"CostPart::sacrifice_another({code})"
    else:
        part = f"CostPart::sacrifice_n({code}, {count})"
    return f"may_pay_cost(you(), Cost::of_parts(&[{part}]))"


def at_random(cost: Node, build: Build) -> str:
    fixed(cost.take("count"), 1, 1)
    cost.expect("random", True, required=True)
    cost.expect("self_ref", False)
    cost.expect("filter", None)
    if PHRASES["random"].search(build.description) is None:
        raise reject("unless_pay@wording", "the text does not say a random discard")
    return "may(you(), &discard_at_random(you(), Amount::Fixed(1)))"


def removed(cost: Node, build: Build) -> str:
    if number(cost.take("count"), 1, 255) != 1:
        raise reject("unless_pay.cost:RemoveCounter.count", "a part could be removed")
    cost.expect("selection", "SingleObject")
    cost.expect("target", None)
    name = cost.take("counter_type")
    if isinstance(name, dict):
        kind = Node(cast(Json, name), "unless_pay.cost.counter_type")
        kind.expect("type", "OfType", required=True)
        name = kind.take("data")
        kind.finish()
    printed, variant = counter_kind(str(name))
    found = REMOVE_PHRASE.search(build.description)
    if found is None or found["counter"] != printed:
        raise reject("unless_pay@wording", "the text does not remove this counter")
    return f"may(you(), &remove_counters(this(), CounterKind::{variant}, 1))"


def offered(value: object, build: Build) -> str | None:
    """The instructions that offer the payment of an `unless_pay` that `Effect::Unless`
    cannot charge, or None for one it charges."""
    node = Node(value, "unless_pay")
    who = node.take("payer")
    cost = Node(node.take("cost"), "unless_pay.cost")
    node.finish()
    kind = cost.fields.get("type")
    random = kind == "Discard" and cost.fields.get("random") is True
    if who != {"type": "Controller"} or not (
        random or kind in ("ReturnToHand", "Sacrifice", "RemoveCounter")
    ):
        return None
    cost.take("type")
    if random:
        text: str | None = at_random(cost, build)
    elif kind == "ReturnToHand":
        text = returned(cost, build)
    elif kind == "Sacrifice":
        text = sacrificed(cost, build)
    else:
        text = removed(cost, build)
    if text is not None:
        cost.finish()
    return text


unless_before: AbilityFieldReader = ABILITY_FIELDS.reader("unless_pay")


def unless_pay(value: object, build: Build, link: Link) -> Wrapper:
    offer = offered(value, build)
    if offer is None:
        wrapper = unless_before(value, build, link)
        return cast(Wrapper, wrapper)
    if cast(Json, link.raw).get("optional") or cast(Json, link.raw).get("player_scope"):
        raise reject("unless_pay@optional", "a payment beside a choice")
    if link.next is not None:
        raise reject("unless_pay@chain", "a payment before a later instruction")

    payment: str = offer

    def wrap(expression: str) -> str:
        if "those()" in expression:
            raise reject("unless_pay@those", "the payment replaces what was acted on")
        return f"sequence(&[{payment}, if_then({NOT_DONE}, &{expression})])"

    return wrap


ANY_MAY = "any_may"
ANY: dict[str, tuple[str, str]] = {
    "AnyPlayer": ("player", "Players::EachPlayer"),
    "AnyOpponent": ("opponent", "Players::EachOpponent"),
}


def optional_for(value: object, build: Build, link: Link) -> Wrapper:
    if not isinstance(value, str) or value not in ANY:
        raise reject("ability.optional_for", f"unsupported {value!r}")
    if cast(Json, link.raw).get("optional") is not True:
        raise reject("ability.optional_for", "nothing optional")
    build.noted[ANY_MAY] = value
    build.may_by_other = build.searched = True
    return lambda expression: expression


def any_may(value: str) -> Reader:
    """Each of the players who may, doing the instruction or not."""
    word: str = ANY[value][0]
    players: str = ANY[value][1]

    def read(code: Node, build: Build) -> str:
        kind = build.consumer
        verb = {"Sacrifice": "sacrifice", "SetTapState": "tap", "Tap": "tap"}.get(kind)
        if verb is None:
            raise reject(f"ability.optional_for@{kind}", "no offer of this instruction")
        found = re.search(
            rf"\bany {word} may {verb} (?P<phrase>[^.]+?)"
            r"(?: of their choice| they control)?\.",
            build.description,
            re.IGNORECASE,
        )
        if found is None:
            raise reject(
                "ability.optional_for@wording", "the text does not say who may"
            )
        target = code.take("target")
        fields = cast(Json, target) if isinstance(target, dict) else {}
        if verb == "sacrifice":
            count = fixed(code.take("count"), 1, 255)
            if fields.get("controller") is not None:
                raise reject("ability.optional_for@controller", "a stated controller")
        else:
            count = 1
            if fields.get("controller") != "ScopedPlayer":
                raise reject("ability.optional_for@controller", "not their own")
            target = {**fields, "controller": None}
            if kind == "SetTapState":
                code.expect("scope", {"type": "Single"}, required=True)
                code.expect("state", {"type": "Tap"}, required=True)
        filtered, other = chosen(target, build, verb, count, found["phrase"])
        if other:
            raise reject("ability.optional_for@another", "another than which")
        if verb == "sacrifice" and count == 1:
            offer = (
                f"may(that_player(), &sacrifice_chosen(that_player(), {filtered}, 1))"
            )
        elif verb == "sacrifice":
            offer = (
                "may_pay_cost(that_player(), Cost::of_parts(&["
                f"CostPart::sacrifice_n({filtered}, {count})]))"
            )
        else:
            build.uses.add(CHOSEN_USE)
            offer = (
                "may_pay_cost(that_player(), Cost::of_parts(&[CostPart::Chosen("
                "CostAction::Tap, Chosen { zone: Zone::Battlefield, "
                f"filter: {filtered}, other: false, measure: Measure::Count(1) }})]))"
            )
        return f"for_each_player({players}, &{offer})"

    return read


timing_before: AbilityFieldReader = ABILITY_FIELDS.reader("target_choice_timing")


def target_choice_timing(value: object, build: Build, link: Link) -> Wrapper | None:
    """An offer to each player chooses its permanents as it resolves anyway."""
    if cast(Json, link.raw).get("optional_for") is not None and value == "Resolution":
        return None
    return cast(Wrapper | None, timing_before(value, build, link))


def own_optional_targeting(
    flag: object, effect_type: object, child: object, description: object
) -> object:
    """A link's `optional_targeting`, without the one Phase copies onto "you may sacrifice"
    from the "up to one target" of a later link, which says it in its own `multi_target`.
    """
    if flag is not True or effect_type != "Sacrifice":
        return flag
    said = str(description).lower().count("up to one target")
    later = child
    while isinstance(later, dict):
        node = cast(Json, later)
        counts = node.get("multi_target")
        if isinstance(counts, dict):
            range_ = cast(Json, counts)
            one_at_most = range_.get("min") in (None, 0) and range_.get("max") == 1
            return False if one_at_most and said == 1 else flag
        later = node.get("sub_ability")
    return flag


WHEN = {"type": "WhenYouDo"}


def one_reflexive(child: object, description: str, under: bool = False) -> object:
    """The chain without the "When you do" that Phase repeats on a later link of the one
    reflexive ability: the text says it once."""
    if description.lower().count("when you do") != 1 or not isinstance(child, dict):
        return child
    node = dict(cast(Json, child))
    if node.get("condition") == WHEN:
        if under:
            node["condition"] = None
        under = True
    if node.get("sub_ability") is not None:
        node["sub_ability"] = one_reflexive(node["sub_ability"], description, under)
    return node


def choice(kind: str, code: Node, build: Build) -> Reader | None:
    value = build.noted.pop(ANY_MAY, None)
    return any_may(str(value)) if value is not None else None


ABILITY_FIELDS.readers["unless_pay"] = unless_pay
ABILITY_FIELDS.register("optional_for", optional_for)
ABILITY_FIELDS.readers["target_choice_timing"] = target_choice_timing
EFFECT_CHOICES.add(choice)
# "If you do, draw two cards." and, on the next line, a sentence of its own: the draft would
# put that line under the "if" too.
AFTER_IF: re.Pattern[str] = re.compile(
    r"\bIf you do,[^\n]*\n.*\bup to one target", re.DOTALL
)


def counted_token(build: Build, before: int, counts: TargetCounts) -> None:
    if AFTER_IF.search(build.description):
        raise reject("ability.multi_target@after-if", 'a sentence after "If you do"')
    counted(build, before, counts)


# "Create a Wicked Role token attached to up to one target creature you control": the one
# target of the instruction takes the counts.
TARGET_SETS.register("Token", counted_token)
TARGET_SETS.register("CopyTokenOf", counted)
