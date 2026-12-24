"""Clauses that Phase splits, joins or words differently from the card.

Here are the readers and matching rules for them, each called from the module that owns the
step:

- `FullyUnlock`, the second event of an eerie ability, `umbra armor`, and "A deck can have
  any number of cards named ~.".
- The strive line, which Phase writes only as the card's `strive_cost`.
- One printed trigger with several events and one limit on its uses, as one ability of
  `Trigger::also` (`once_events`).
- A mode that names its own card otherwise than Phase does (`mode_header`).
- Sentences of one printed line that are an ability each (`split_lines`).
- An activated ability of an instant or sorcery that works from another zone
  (`beside_spell`).
"""

from __future__ import annotations

import re
from collections.abc import Iterable
from dataclasses import replace
from typing import cast

from ... import clause_text, render_diff
from .. import triggers
from ..build import Ability, Build
from ..costs import mana_cost
from ..hoist import TRIGGER_CONST
from ..modal_words import ACTIVATED
from ..node import Json, Node, Unsupported, node_kind, tag
from ..registry import CARD_FIELDS, KEYWORDS, TRIGGERS
from ..trigger_events import finish

ROOM: Json = {
    "type": "Typed",
    "type_filters": [{"Subtype": "Room"}],
    "controller": None,
    "properties": [],
}


def fully_unlock(node: Node, build: Build) -> list[Ability]:
    """ "Whenever you fully unlock a Room", which eerie pairs with an enchantment entering."""
    node.expect("valid_card", ROOM, required=True)
    node.expect("valid_target", {"type": "Controller"}, required=True)
    node.expect("trigger_zones", ["Battlefield"], required=True)
    for key in ("origin", "destination", "phase", "valid_source"):
        node.expect(key, None)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("batched", False)
    return finish(
        node, build, "Ability::triggered(&Trigger::fully_unlocks_room(Players::You))"
    )


def unlock_door(node: Node, build: Build) -> list[Ability]:
    """ "When you unlock this door" (CR 709.5h), a Room half's own trigger."""
    for key in (
        "valid_card",
        "valid_target",
        "valid_source",
        "origin",
        "destination",
        "phase",
    ):
        node.expect(key, None)
    node.expect("trigger_zones", ["Battlefield"], required=True)
    node.expect("damage_kind", "Any")
    node.expect("secondary", False)
    node.expect("batched", False)
    return finish(node, build, "Ability::triggered(&Trigger::UNLOCKS_THIS_DOOR)")


def umbra_armor(value: object, build: Build) -> Ability:
    said = [
        line for line in build.oracle_lines if line.strip().lower() == "umbra armor"
    ]
    if value is not None or len(said) != 1:
        raise Unsupported("keyword TotemArmor: not said", "keyword:TotemArmor")
    build.description = said[0]
    return Ability("Ability::umbra_armor()")


ANY_NUMBER_LINE = "A deck can have any number of cards named "


def deck_copy_limit(value: object, build: Build) -> list[tuple[str, Ability]]:
    node = Node(value, "deck_copy_limit")
    kind = node.take("type")
    if kind != "Unlimited":
        raise Unsupported(
            f"deck_copy_limit: unsupported {kind!r}",
            node_kind("deck_copy_limit", kind),
        )
    node.finish()
    said = [line for line in build.oracle_lines if line.startswith(ANY_NUMBER_LINE)]
    if len(said) != 1:
        raise Unsupported("deck_copy_limit: not said", "deck_copy_limit.line")
    return [(said[0], Ability("Ability::ANY_NUMBER_IN_DECK"))]


def strive(value: object, build: Build) -> list[tuple[str, Ability]]:
    """The strive ability (CR 207.2c), from the increase that Phase puts on the card."""
    increase = mana_cost(value)
    symbols = increase.removeprefix('mana("').removesuffix('")')
    said = (
        f"Strive — This spell costs {symbols} more to cast for each target beyond the "
        "first."
    )
    if said not in build.oracle_lines:
        raise Unsupported("strive_cost: not said", "strive_cost.line")
    return [
        (
            said,
            Ability(
                "Ability::rule_change(&RuleChange::spell_costs(Players::You, "
                f"Filter::Any, SpellCost::PerExtraTarget(&{increase})))"
                ".on_the_stack().strive()"
            ),
        )
    ]


def suspend_triggers(field: str, raw: dict[str, object]) -> bool:
    """The two triggered abilities of suspend (CR 702.62a), which Phase lists with a
    description that cites the rule. `Ability::suspend` is followed by its own."""
    said = raw.get("description")
    return (
        field == "triggers"
        and isinstance(said, str)
        and said.startswith("CR 702.62a: ")
        and raw.get("trigger_zones") == ["Exile"]
        and raw.get("valid_card") == {"type": "SelfRef"}
    )


# Where an activated ability of a card works when that is not the battlefield.
ELSEWHERE = (".in_graveyard()", ".in_hand()")


def beside_spell(expression: str) -> bool:
    """Whether an instant or sorcery has `expression` beside its spell ability: an
    activated ability of the card in another zone (CR 113.6)."""
    return expression.startswith("Ability::activated") and any(
        zone in expression for zone in ELSEWHERE
    )


def split_lines(
    text: tuple[str, ...],
    said: Iterable[str],
    context: render_diff.Context,
) -> tuple[str, ...]:
    """`text` with each line that is several of the candidates' texts `said` split into
    them: "~ enters tapped. As it enters, choose a color." is two abilities."""
    if context.spell:
        return text
    known = {render_diff.normalize(one, context).casefold() for one in said}
    found: list[str] = []
    for line in text:
        parts = re.split(r"(?<=\.) ", line)
        if (
            len(parts) > 1
            and line.casefold() not in known
            and all(part.casefold() in known for part in parts)
        ):
            found.extend(parts)
        else:
            found.append(line)
    return tuple(found)


def printed_words(words: dict[str, str], name: str) -> dict[str, str]:
    """`words` with each also keyed as a normalised clause writes it: the card's name in
    "ED-E My Love" is `~` there."""
    context = render_diff.context_of(name, [name], False)
    said = {
        render_diff.unify_self_reference(word, context).casefold(): word
        for word in words.values()
    }
    return {**words, **said}


def said_with_instead(description: str, sentence: str) -> str:
    """The text of an ability whose second sentence replaces its first ("... deals 6 damage
    instead if you attacked this turn."): both sentences, where the second begins with no
    word, or with "Raid", which the renderer leaves out. Another ability word on a later
    sentence has no way to be said."""
    word, dash, _ = sentence.partition(" — ")
    if sentence == description or (dash and word != "Raid"):
        return ""
    return f"{description}\n{sentence}"


def unmatched_reason(sentence: str, words: dict[str, str]) -> str | None:
    """The node kind of an unmatched "[Word] — ... instead ..." clause: the word belongs to
    a later sentence of an ability, which no card definition can say."""
    prefix, dash, body = sentence.partition("—")
    if dash and prefix.strip().casefold() in words and re.search(r"\binstead\b", body):
        return "ability.word@instead"
    return None


def mode_texts(lines: list[str], heading: str, texts: list[str]) -> list[str]:
    """The bullets under `heading`, as Oracle words the modes `texts`."""
    at = lines.index(heading) + 1
    return [line.removeprefix("• ") for line in lines[at : at + len(texts)]]


def mode_header(
    lines: list[str],
    texts: list[str],
    trigger: str | None,
    name: str,
) -> tuple[str, str] | None:
    """`modal_words.header` for bullets that name the card as Oracle does ("this token",
    "Gandalf") where Phase writes `~`."""
    context: render_diff.Context = render_diff.context_of(name, [name], False)

    def said(line: str, text: str) -> bool:
        one = render_diff.normalize(line.removeprefix("• "), context)
        two = render_diff.normalize(text, context).replace("} .", "}.")
        return line.startswith("• ") and clause_text.same(one, two, name, False)

    found: set[tuple[str, str]] = set()
    for at in range(1, len(lines) - len(texts) + 1):
        bullets = lines[at : at + len(texts)]
        after = lines[at + len(texts) : at + len(texts) + 1]
        if not all(map(said, bullets, texts)) or "".join(after).startswith("•"):
            continue
        line = lines[at - 1]
        if trigger is None:
            match = ACTIVATED.fullmatch(line)
            if match:
                found.add((line, match["choice"]))
            continue
        head, comma, choice = line.rpartition(", choose ")
        _, dash, plain = head.partition(" — ")
        heads = [head, plain] if dash else [head]
        wanted = render_diff.normalize(trigger, context)
        if comma and any(
            clause_text.same(render_diff.normalize(one, context), wanted, name, False)
            for one in heads
        ):
            found.add((line, f"choose {choice}"))
    return found.pop() if len(found) == 1 else None


EQUIP_QUALITY: re.Pattern[str] = re.compile(
    r"^Equip (?:(?P<quality>legendary creature|[A-Z][a-z]+) )?(?:\{[^}]+\})+$"
)


def equip_target(line: str) -> Json | None:
    """The target Phase gives the equip ability of the line `line`, or None for a line
    that is no equip of mana alone."""
    match = EQUIP_QUALITY.match(line)
    if match is None:
        return None
    quality = match["quality"]
    types: list[object] = ["Creature"]
    properties: list[object] = []
    if quality == "legendary creature":
        properties.append({"type": "HasSupertype", "value": "Legendary"})
    elif quality:
        types.append({"Subtype": quality})
    return {
        "type": "Typed",
        "type_filters": types,
        "controller": "You",
        "properties": properties,
    }


def equip_line(lines: list[str], mana: str, used: list[str]) -> str | None:
    """The equip line not in `used` whose cost is `mana`, a `mana("..")` expression:
    Phase lists the equip keywords in another order than the lines."""
    symbols = mana.removeprefix('mana("').removesuffix('")')
    found = [
        line for line in lines if line not in used and line.endswith(f" {symbols}")
    ]
    return found[0] if found else None


def head_says_may(execute: dict[str, object]) -> bool:
    """Whether an optional `execute` is "you may tap or untap target permanent": a target
    head and then a choice between the two, whose reader needs the ability's "may"."""
    child = execute.get("sub_ability")
    return (
        execute.get("optional") is True
        and tag(execute.get("effect")) == "TargetOnly"
        and isinstance(child, dict)
        and tag(cast(Json, child).get("effect")) == "ChooseOneOf"
    )


ONCE = {"type": "OncePerTurn"}
ONCE_METHOD = ".triggers_once_each_turn()"
HEAD = "Ability::triggered(&"


def shares_limit(found: list[Node]) -> bool:
    """Whether the triggers `found`, in printed order, share "This ability triggers only
    once each turn": each has the constraint, and Phase counts each later one's place after
    the first in `limit_leader_offset`."""
    return all(
        node.fields.get("constraint") == ONCE
        and node.fields.get("limit_leader_offset") == (index or None)
        and "This ability triggers only once each turn"
        in str(node.fields.get("description"))
        for index, node in enumerate(found)
    )


def event_head(node: Node, build: Build) -> tuple[Ability, str] | None:
    """The ability of one trigger of a printed pair and the trigger consts its builder
    names, inlined so that two of them compare, leaving nothing in `build`."""
    mark, uses = build.mark(), set(build.uses)
    fields = {k: v for k, v in node.fields.items() if k != "limit_leader_offset"}
    try:
        drafted = triggers.abilities(fields, build)
        if len(drafted) != 1:
            return None
        head = drafted[0].builder
        for line in build.statics:
            if const := TRIGGER_CONST.match(line):
                value = line.split(" = ", 1)[1].removesuffix(";")
                head = re.sub(rf"\b{const[1]}\b", lambda _: value, head)
        return drafted[0], head
    except Unsupported:
        return None
    finally:
        build.rollback(mark, uses)


def shared_trigger(build: Build, head: str) -> str:
    """The head `head` of one event, as a `const` of its own where it is not a plain call."""
    name = f"EVENT_TRIGGER_{len(build.statics)}"
    build.statics.append(f"const {name}: Trigger = {head};")
    return name


# "Whenever ... and whenever ...", which `Trigger::also` says and two abilities don't.
AND_WHEN: re.Pattern[str] = re.compile(r" and (?:when|whenever) ")


def also_events(found: list[Node], build: Build, *, once: bool) -> list[Ability] | None:
    """One ability that any of the events of `found` triggers, with `once` each turn."""
    events = [event_head(node, build) for node in found]
    heads: list[str] = []
    after: set[str] = set()
    for one in events:
        if one is None:
            return None
        parts = split_head(one[1])
        if parts is None:
            return None
        heads.append(parts[0])
        after.add(parts[1])
    # What follows the trigger, such as the zone it works in, is one for the ability.
    if len(after) != 1 or (ONCE_METHOD in (suffix := after.pop())) != once:
        return None
    drafted = [one[0] for one in events if one is not None]
    if len(set(heads)) != len(heads) or any(
        (one.effects, one.targets) != (drafted[0].effects, drafted[0].targets)
        or one.relative_index is not None
        for one in drafted
    ):
        return None
    # Draft the effect once more to keep the statics and tokens it needs.
    fields = {k: v for k, v in found[0].fields.items() if k != "limit_leader_offset"}
    first = triggers.abilities(fields, build)[0]
    joined = shared_trigger(build, heads[-1])
    for head in reversed(heads[1:-1]):
        joined = shared_trigger(build, f"{head}.also(&{joined})")
    both = shared_trigger(build, f"{heads[0]}.also(&{joined})")
    return [replace(first, builder=f"{HEAD}{both}){suffix}")]


def split_head(head: str) -> tuple[str, str] | None:
    """The trigger of a `Ability::triggered(&..)` head and what follows the call."""
    if not head.startswith(HEAD):
        return None
    depth = 1
    for index in range(len(HEAD), len(head)):
        depth += {"(": 1, ")": -1}.get(head[index], 0)
        if depth == 0:
            return head[len(HEAD) : index], head[index + 1 :]
    return None


TRIGGERS.register("FullyUnlock", fully_unlock)
TRIGGERS.register("UnlockDoor", unlock_door)
KEYWORDS.register("TotemArmor", umbra_armor)
CARD_FIELDS.register("deck_copy_limit", deck_copy_limit)
