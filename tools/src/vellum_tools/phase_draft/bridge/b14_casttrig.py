"""Trigger events that Phase says with a field or wording the mode's own reader refuses.

One wrapper around every trigger reader claims these shapes and leaves every other one to
the reader of its mode:

- "Whenever enchanted land is tapped for mana, its controller adds ...": Phase adds the
  recipient and `player_scope`, which say what a triggered mana ability already means (the
  player who tapped gets the mana, CR 106.12a).
- A spell cast, or a crime or sacrifice, "during an opponent's turn" or "during your turn".
- A crime an opponent commits, a spell an opponent casts or copies, life an opponent or
  any player loses, a card any player draws, permanents sacrificed "one or more" at a time,
  and counters that a named player puts.
- A spell with a power, a color combination, a subtype list or `{X}` in its mana cost.
- A `valid_target` that only repeats the player the effect targets.

A shape the vocabulary would widen or narrow is left alone, so the mode's reader refuses it.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from dataclasses import replace
from typing import cast

from ..build import Ability, Build, Target
from ..node import COLORS, Json, Node, Unsupported, tag
from ..registry import (
    CONSTRAINTS,
    TARGETS,
    TRIGGER_WRAPPERS,
    TargetReader,
    TriggerReader,
)
from ..target_counts import TargetCounts
from ..subtypes import subtype_variants
from ..targets import filter_of
from ..trigger_events import subject
from .b2_targets_filter import cast_who
from .b4_trigger_limits_do_once import do_once as _do_once
from .b4_trigger_limits import FIRST_TIME_HEADS
from .b7_triggers_events import (
    SACRIFICERS,
    constructed,
    finish,
    subject as sacrificed_subject,
    typed,
)

SELF: Json = {"type": "SelfRef"}
CONTROLLER: Json = {"type": "Controller"}
ANY_PLAYER: Json = {"type": "Player"}
YOU: Json = {**typed([]), "controller": "You"}
OPPONENT: Json = {**typed([]), "controller": "Opponent"}

YOUR_TURN = " during your turn"
OPPONENTS_TURN = " during an opponent's turn"
WHILE_OPPONENTS = ".triggers_while(&Condition::TurnOf(Players::EachOpponent))"
FIRST_TIME = " for the first time each turn"

TARGETS_A_PLAYER: re.Pattern[str] = re.compile(r"\btarget (?:player|opponent)\b")
# The modes whose `valid_target` can be nothing but the effect's target: the event's player
# is said elsewhere, by the subject or by "you".
REPEATED_TARGET_MODES: frozenset[str] = frozenset({"Sacrificed", "Cycled", "Taps"})

LOSES_LIFE: tuple[tuple[str, Json, str], ...] = (
    ("an opponent loses life", OPPONENT, "each_opponent()"),
    ("a player loses life", ANY_PLAYER, "each_player()"),
)
YOUR_LOSSES = "Ability::triggered(&const { Trigger::loses_life(Players::You) })"

PUT: re.Pattern[str] = re.compile(
    r"^Whenever (?P<who>you put) (?P<many>one or more counters|a counter) on "
    r"(?P<subject>(?:another|an?) (?:[A-Z]\w+(?:, [A-Z]\w+)*,? or [A-Z]\w+[^,]*|[^,]+)), "
)
PUT_QUALIFIER: re.Pattern[str] = re.compile(
    r"\b(?:and|if|while|during|for the first time|one or more)\b"
)
SEVERAL_SACRIFICED: re.Pattern[str] = re.compile(
    r"^Whenever you sacrifice one or more (?P<other>other )?(?P<what>[^,]+?), "
)

CAST: re.Pattern[str] = re.compile(
    r"^Whenever (?P<who>you cast|a player casts|an opponent casts) an? "
    r"(?P<phrase>.+?\bspell\b(?: with [^,]+)?), "
)
POWER: re.Pattern[str] = re.compile(r"^creature spell with power (\d+) or greater$")
COLOR_PAIR: re.Pattern[str] = re.compile(
    r"^(white|blue|black|red|green) or (white|blue|black|red|green) "
    r"instant or sorcery spell$"
)
SUBTYPES: re.Pattern[str] = re.compile(
    r"^(?P<list>[A-Z]\w+(?:, [A-Z]\w+)*,? or [A-Z]\w+) (?P<kind>creature|permanent) spell$"
)
FIRST_X: str = (
    "Whenever you cast your first spell with {X} in its mana cost each turn, "
)
HAS_X: Json = {**typed([]), "properties": [{"type": "HasXInManaCost"}]}


def cast_trigger(node: Node, build: Build) -> list[Ability] | None:
    """A cast of a spell with a quality that the other cast readers do not say, or None."""
    found = CAST.match(build.description)
    if found is None:
        return None
    spell = spell_filter(found["phrase"], node.fields.get("valid_card"), build)
    if spell is None:
        return None
    whose = cast_who(found["who"], node.fields.get("valid_target"))
    if whose is None:
        return None
    node.take("valid_card")
    node.take("valid_target")
    node.expect("constraint", None)
    node.expect("condition", None)
    return finish(node, build, constructed(f"casts({whose}, {spell})"), found)


def either(kind: str, properties: list[Json]) -> Json:
    return {**typed([kind] if kind else [], properties), "controller": None}


def spell_filter(phrase: str, valid_card: object, build: Build) -> str | None:
    """The `Filter` of the spell that `phrase` names, when Phase's `valid_card` says
    exactly the same, or None."""
    if power := POWER.match(phrase):
        value = {"type": "Fixed", "value": int(power[1])}
        stat: Json = {"type": "PowerGE", "value": value}
        if valid_card != typed(["Creature"], [stat]):
            return None
        return filter_of(Node(valid_card, "valid_card"), build)
    if phrase == "nonartifact spell":
        non = {"Non": "Artifact"}
        if valid_card not in (
            either("", []) | {"type_filters": ["Card", non]},
            either("", []) | {"type_filters": [non]},
        ):
            return None
        return "Filter::Not(&Filter::Types(Types::ARTIFACT))"
    if phrase == "multicolored spell":
        # Phase's "two or more colors" reaches here in either of two forms.
        forms: tuple[Json, ...] = (
            {"type": "Multicolored"},
            {"type": "ColorCount", "comparator": "GE", "count": 2},
        )
        if valid_card not in [typed([], [form]) for form in forms]:
            return None
        return "Filter::Multicolored"
    if pair := COLOR_PAIR.match(phrase):
        colors = [word.capitalize() for word in pair.groups()]
        listed = [
            typed([kind], [{"type": "HasColor", "color": color}])
            for kind in ("Instant", "Sorcery")
            for color in colors
        ]
        # A union of colors prints them in their own order (CR 105.1).
        order = list(COLORS)
        if valid_card != {"type": "Or", "filters": listed} or order.index(
            colors[0]
        ) >= order.index(colors[1]):
            return None
        first, second = (color.upper() for color in colors)
        return (
            f"Filter::All(&[Filter::Colors(Colors::{first}.union(Colors::{second})), "
            "instant_or_sorcery()])"
        )
    if listed_types := SUBTYPES.match(phrase):
        names = re.split(r",? or |, ", listed_types["list"])
        kind = listed_types["kind"].capitalize()
        branches = [
            {**typed([]), "type_filters": [kind, {"Subtype": name}]} for name in names
        ]
        if valid_card != {"type": "Or", "filters": branches} or not all(
            name in subtype_variants() for name in names
        ):
            return None
        subtypes = ", ".join(
            f"Filter::Subtype(Subtype::{subtype_variants()[name]})" for name in names
        )
        return (
            f"Filter::All(&[Filter::Types(Types::{kind.upper()}), "
            f"Filter::AnyOf(&[{subtypes}])])"
        )
    return None


def first_x_spell(node: Node, build: Build) -> list[Ability] | None:
    constraint = {"type": "NthSpellThisTurn", "n": 1, "filter": HAS_X}
    if (
        not build.description.startswith(FIRST_X)
        or node.fields.get("constraint") != constraint
        or node.fields.get("valid_card") != HAS_X
        or node.fields.get("valid_target") != YOU
    ):
        return None
    for field in ("constraint", "valid_card", "valid_target"):
        node.take(field)
    node.expect("condition", None)
    head = constructed(
        "casts(Players::You, Filter::ManaCostHasX)"
        ".numbered(CastNumber::ByCasterMatching(1))"
    )
    found = re.match(re.escape(FIRST_X), build.description)
    return finish(node, build, head, found)


def during(previous: TriggerReader, node: Node, build: Build) -> list[Ability] | None:
    """A trigger whose event is limited to one player's turns. The words are taken off the
    description for the event's reader, then the limit is added to what it built."""
    mode, limit = build.trigger_mode, tag(node.fields.get("constraint"))
    text = build.description
    clause = text.split(", ")[0]
    if clause.endswith(OPPONENTS_TURN):
        # Phase's constraint reaches the reader of a cast trigger only.
        if mode != "SpellCast" or limit != "OnlyDuringOpponentsTurn":
            return None
        words, after = OPPONENTS_TURN, WHILE_OPPONENTS
    elif clause.endswith(YOUR_TURN):
        # `b13_trigopt` adds "during your turn" to every other trigger.
        if mode not in ("CommitCrime", "Sacrificed") and not (
            mode == "SpellCast" and limit == "OnlyDuringYourTurn"
        ):
            return None
        words = YOUR_TURN
        after = (
            ".triggers_while(&Condition::TurnOf(Players::You))"
            if mode == "SpellCast"
            else ""
        )
    else:
        return None
    if mode == "SpellCast":
        constraint = Node(node.take("constraint"), "constraint")
        constraint.take("type")
        constraint.finish()
    build.description = text.replace(words, "", 1)
    try:
        drafts = previous(node, build)
    finally:
        build.description = text
    if any(".triggers_while(" in draft.builder for draft in drafts):
        raise Unsupported("trigger.constraint: two limits", "constraint:two-limits")
    return [replace(draft, builder=f"{draft.builder}{after}") for draft in drafts]


def mana_for_controller(
    previous: TriggerReader, node: Node, build: Build
) -> list[Ability] | None:
    """A triggered mana ability that names who gets the mana."""
    execute = node.fields.get("execute")
    if not isinstance(execute, dict) or "player_scope" not in execute:
        return None
    body = dict(cast(Json, execute))
    effect = body.get("effect")
    if body.pop("player_scope") != {"type": "TriggeringPlayer"}:
        return None
    if not isinstance(effect, dict) or cast(Json, effect).get("type") != "Mana":
        return None
    mana = dict(cast(Json, effect))
    target = mana.pop("target", None)
    words = {
        "ParentTargetController": "its controller adds",
        "TriggeringPlayer": "that player adds",
    }
    said = [
        phrase
        for recipient, phrase in words.items()
        if target == {"role": "Recipient", "recipient": {"type": recipient}}
    ]
    if not said or said[0] not in build.description:
        return None
    body["effect"] = mana
    produced = mana.get("produced")
    if produced == {"type": "TriggerEventManaType"}:
        return mana_of_the_type(node, build, body)
    if isinstance(produced, dict):
        count = cast(Json, produced).get("count")
        if tag(count) == "Ref":
            raise Unsupported(
                "trigger:TapsForMana: a counted amount of mana",
                "trigger:TapsForMana.count:Ref",
            )
    node.fields["execute"] = body
    return previous(node, build)


def mana_of_the_type(node: Node, build: Build, body: Json) -> list[Ability] | None:
    """ "adds one mana of any type that land produced" (`Added::TypeProduced`)."""
    # Imported here: it wraps readers that modules imported after this one register.
    from .b4_tapped_for_mana import TYPE_PRODUCED_DESCRIPTIONS

    text = build.description.replace(
        ", its controller adds one mana of any type that land produced.", ""
    )
    if build.description in TYPE_PRODUCED_DESCRIPTIONS:
        tapped = TYPE_PRODUCED_DESCRIPTIONS[build.description]
    elif (
        text
        == "Whenever a player taps a Mountain, Forest, or Plains for mana, that player adds one mana of any type that land produced."
    ):
        lands = ", ".join(
            f"Filter::Subtype(Subtype::{name})"
            for name in ("Mountain", "Forest", "Plains")
        )
        tapped = f"Tapped::A(Filter::AnyOf(&[{lands}]))"
    else:
        return None
    code = Node(body, "trigger.execute")
    for field, value in (
        ("kind", "Spell"),
        ("cost", None),
        ("sub_ability", None),
        ("duration", None),
        ("description", None),
        ("target_prompt", None),
        ("condition", None),
        ("optional_targeting", False),
        ("optional", False),
        ("forward_result", False),
        ("sorcery_speed", False),
    ):
        code.expect(field, value)
    code.take("effect")
    code.finish()
    for field, value in (
        ("trigger_zones", ["Battlefield"]),
        ("origin", None),
        ("destination", None),
        ("phase", None),
        ("optional", False),
        ("damage_kind", "Any"),
        ("secondary", False),
        ("valid_source", None),
        ("valid_target", None),
        ("batched", False),
    ):
        node.expect(field, value)
    node.take("valid_card")
    node.take("execute")
    return [
        Ability(
            f"Ability::mana_change(&ManaChange::adds({tapped}, Added::TypeProduced))"
        )
    ]


def opponents_crime(node: Node, build: Build) -> list[Ability] | None:
    found = re.match(r"^Whenever an opponent commits a crime, ", build.description)
    if found is None or node.fields.get("valid_target") != OPPONENT:
        return None
    node.take("valid_target")
    return finish(node, build, constructed("commits_crime(each_opponent())"), found)


def opponent_casts_or_copies(node: Node, build: Build) -> list[Ability] | None:
    found = re.match(
        r"^Whenever an opponent casts or copies an instant or sorcery spell, ",
        build.description,
    )
    spells = {"type": "Or", "filters": [typed(["Instant"]), typed(["Sorcery"])]}
    if (
        found is None
        or node.fields.get("valid_target") != OPPONENT
        or node.fields.get("valid_card") != spells
    ):
        return None
    node.take("valid_target")
    node.take("valid_card")
    head = constructed("casts_or_copies(each_opponent(), instant_or_sorcery())")
    return finish(node, build, head, found)


def lost_life(
    previous: TriggerReader, node: Node, build: Build
) -> list[Ability] | None:
    text = build.description
    if text.startswith(f"Whenever you lose life{FIRST_TIME}, "):
        build.description = text.replace(FIRST_TIME, "", 1)
        try:
            drafts = previous(node, build)
        finally:
            build.description = text
        # The head that the first-time constraint's reader knows.
        return [replace(draft, builder=YOUR_LOSSES) for draft in drafts]
    for words, player, whose in LOSES_LIFE:
        found = re.match(rf"^Whenever {words}, ", text)
        if found and node.fields.get("valid_target") == player:
            node.take("valid_target")
            node.expect("life_amount", None)
            return finish(node, build, constructed(f"loses_life({whose})"), found)
    return None


def drawn(previous: TriggerReader, node: Node, build: Build) -> list[Ability] | None:
    text = build.description
    target = node.fields.get("valid_target")
    if re.match(r"^Whenever you draw ", text) and target in (None, YOU):
        node.fields["valid_target"] = None
        # A modal trigger's description stops at its event.
        if "," not in text:
            build.description = f"{text.rstrip()}, "
        try:
            return previous(node, build)
        finally:
            build.description = text
    found = re.match(
        r"^Whenever a player draws (?P<what>a card|their second card each turn), ",
        text,
    )
    if found is None or target not in (None, ANY_PLAYER):
        return None
    second = found["what"] != "a card"
    constraint = node.take("constraint")
    if constraint != ({"type": "NthDrawThisTurn", "n": 2} if second else None):
        raise Unsupported(
            "trigger.constraint: the draws the words do not say",
            "triggers:Drawn.constraint",
        )
    node.take("valid_target")
    head = "draws_nth(each_player(), 2)" if second else "draws(each_player())"
    return finish(node, build, constructed(head), found)


def several_sacrificed(node: Node, build: Build) -> list[Ability] | None:
    """ "Whenever you sacrifice one or more [permanents]"."""
    found = SEVERAL_SACRIFICED.match(build.description)
    if found is None or node.fields.get("batched") is not True:
        return None
    if re.search(r"\b(?:and|or|during|while)\b", found["what"]):
        return None
    who = sacrificed_subject(node.take("valid_card"), build, sacrificer="you sacrifice")
    if who.startswith("vellum_card::Subject::Another(") != bool(found["other"]):
        return None
    players, _ = SACRIFICERS["you sacrifice"]
    head = (
        "Ability::triggered(&const { "
        f"Trigger::sacrifices({players}, {who}).batched() }})"
    )
    return finish(node, build, head, found, batched=True)


def counters_you_put(node: Node, build: Build) -> list[Ability] | None:
    """ "Whenever you put [counters of any kind] on [a permanent]"."""
    found = PUT.match(build.description)
    if (
        found is None
        or PUT_QUALIFIER.search(found["subject"])
        or node.fields.get("counter_filter") is not None
        or node.fields.get("valid_target") != CONTROLLER
    ):
        return None
    batched = found["many"] != "a counter"
    node.expect("batched", batched)
    node.take("valid_target")
    who = subject(node.take("valid_card"), build)
    trigger = f"Trigger::counters_put(None, {who})"
    if batched:
        trigger += ".batched()"
    trigger += ".whose(Players::You)"
    head = f"Ability::triggered(&const {{ {trigger} }})"
    return finish(node, build, head, found)


def claimed(previous: TriggerReader, node: Node, build: Build) -> list[Ability] | None:
    mode = build.trigger_mode
    if (
        mode in REPEATED_TARGET_MODES
        and node.fields.get("valid_target") == ANY_PLAYER
        and TARGETS_A_PLAYER.search(build.description)
    ):
        node.fields["valid_target"] = None
    if (result := during(previous, node, build)) is not None:
        return result
    readers: dict[str, Callable[[], list[Ability] | None]] = {
        "TapsForMana": lambda: mana_for_controller(previous, node, build),
        "SpellCast": lambda: first_x_spell(node, build) or cast_trigger(node, build),
        "CommitCrime": lambda: opponents_crime(node, build),
        "SpellCastOrCopy": lambda: opponent_casts_or_copies(node, build),
        "LifeLost": lambda: lost_life(previous, node, build),
        "Drawn": lambda: drawn(previous, node, build),
        "Sacrificed": lambda: several_sacrificed(node, build),
        "CounterAdded": lambda: counters_you_put(node, build),
    }
    reader = readers.get(mode)
    return reader() if reader else None


def triggers(previous: TriggerReader) -> TriggerReader:
    def read(node: Node, build: Build) -> list[Ability]:
        # The mode's own reader takes "you" commits a crime with no player named.
        if (
            build.trigger_mode == "CommitCrime"
            and node.fields.get("valid_target") == CONTROLLER
            and build.description.startswith("Whenever you commit a crime")
        ):
            node.fields["valid_target"] = None
        result = claimed(previous, node, build)
        return previous(node, build) if result is None else result

    return read


def do_once(node: Node, build: Build, expression: str) -> str:
    """Phase can say that the indicated action spends a "Do this only once each turn",
    which is what `Limit::DoOnceEachTurn` means (CR 603.2h)."""
    if node.fields.get("spent_by") == "IndicatedAction":
        node.take("spent_by")
    return _do_once(node, build, expression)


# The events here that happen to one player, whom "they" names. A cast or copy names no
# player that a card may refer to, so "they" after one is refused.
EVENT_PLAYER: re.Pattern[str] = re.compile(
    r"^Whenever (?:an opponent loses life|a player loses life|a player draws a card), "
)
# Words that could make "that player" someone other than the event's.
OTHER_PLAYER: re.Pattern[str] = re.compile(
    r"\btarget\b|\beach (?:player|opponent)\b|\bcontroller\b|\bowner\b"
    r"|\bdefending\b|\bchooses?\b"
)
_triggering_player: TargetReader = TARGETS.reader("TriggeringPlayer")


def event_player(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    found = EVENT_PLAYER.match(build.description)
    if found is None or OTHER_PLAYER.search(build.description[found.end() :]):
        return _triggering_player(node, build, up_to)
    node.expect("type", "TriggeringPlayer")
    node.finish()
    return Target(players="that_player()")


TARGETS.readers["TriggeringPlayer"] = event_player
CONSTRAINTS.readers["OncePerTurn:do-once"] = do_once
FIRST_TIME_HEADS[YOUR_LOSSES] = re.compile(r"Whenever you lose life")
TRIGGER_WRAPPERS.add(triggers)
