"""Effects whose recipient Phase leaves out, or names in a way the family readers refuse.

- "Target opponent" as the controller of a filter (`TargetOpponent`): the permanents or
  cards of the player the ability targets.
- "Blight N" with no `target`: the controller blights.
- "You may put a [type] card from your hand onto the battlefield" after a sentence that
  targets: only that sentence says whether the card is targeted.
- "Counter that spell" or "counter it" in a cast trigger: the spell that was cast.
- "... loses the game" where Phase also writes who loses as the `target`.
- "Target opponent discards" where Phase writes an opponent's `Typed` filter with no type.
- "Target player reveals their hand and discards all [type] cards."

Every count of players past one is one player here: "they" after "target opponent" is that
player, never each opponent.
"""

from __future__ import annotations

import json
import re
from typing import cast

from ..build import Build
from ..node import Json, Node, Unsupported, tag
from ..registry import CONTROLLERS, EFFECTS, FOLDS, Reader
from ..targets import typed_filters
from .b7_effects_actions import description as sentence
from .b13_controllers import PLAYER_TARGETS

OPPONENT_SPEC: str = PLAYER_TARGETS[1][0]
OPPONENT_WORDS: str = PLAYER_TARGETS[1][1]
# "Target opponent or planeswalker" is another target, which has no `TargetSpec`.
EITHER: re.Pattern[str] = re.compile(r"\btarget opponent or\b")
BLIGHT: re.Pattern[str] = re.compile(
    r"(?:^|[,:] |\band |\byou may )blight (\d)\b", re.IGNORECASE
)
OTHER_BLIGHTER: re.Pattern[str] = re.compile(
    r"\b(?:player|opponent|controller|owner)s?\b[^.]*\bblight", re.IGNORECASE
)
FROM_HAND: re.Pattern[str] = re.compile(
    r"\bput an? [^.]*? card from your hand onto the battlefield[^.]*\.", re.IGNORECASE
)
COUNTERED: re.Pattern[str] = re.compile(
    r"\bcounter (?:that spell|it)(?=[.,]| and\b| unless\b)", re.IGNORECASE
)
# Who Phase writes as the loser, and the reader's own word for that player.
LOSERS: dict[str, str] = {
    "Player": "lose_game(target_player())",
    "Controller": "lose_game(you())",
    "TriggeringPlayer": "lose_game(that_player())",
}
REVEAL_DISCARD: re.Pattern[str] = re.compile(
    r"^Target (player|opponent) reveals their hand and discards all (nonland|land) cards\.$"
)


def reject(where: str, why: str) -> Unsupported:
    return Unsupported(f"{where}: {why}", f"{where}@{why}")


def target_opponent(build: Build, targeted: bool) -> str:
    """The permanents or cards of the ability's one target opponent."""
    if targeted:
        raise reject("target.controller:TargetOpponent", "target")
    text = build.description.lower()
    if EITHER.search(text):
        raise reject("target.controller:TargetOpponent", "or-planeswalker")
    players = [
        index
        for index, spec in enumerate(build.targets)
        if spec.startswith(tuple(spec for spec, _ in PLAYER_TARGETS))
    ]
    if not players:
        if text.count(OPPONENT_WORDS) != 1 or "target player" in text:
            raise reject("target.controller:TargetOpponent", "player")
        build.add_target(OPPONENT_SPEC)
        return "Filter::Whose(&target_player())"
    if len(players) != 1 or not build.targets[players[0]].startswith(OPPONENT_SPEC):
        raise reject("target.controller:TargetOpponent", "player")
    index = players[0]
    name = "target_player()" if index == 0 else f"nth_target_player({index})"
    return f"Filter::Whose(&{name})"


def controller_blights(previous: Reader) -> Reader:
    def read(node: Node, build: Build) -> str:
        if "target" not in node.fields:
            text = sentence(build)
            found = BLIGHT.findall(text)
            if (
                len(found) != 1
                or OTHER_BLIGHTER.search(text)
                or found[0] != str(node.fields.get("count"))
            ):
                raise reject("effect:BlightEffect.target", "wording")
            node.fields["target"] = {"type": "ParentTarget"}
        return previous(node, build)

    return read


def own_sentence(previous: Reader) -> Reader:
    """`ChangeZone` from the hand, read from the sentence that says it."""

    def read(code: Node, build: Build) -> str:
        whole = build.description
        found = FROM_HAND.findall(whole)
        if (
            code.fields.get("origin") != "Hand"
            or code.fields.get("destination") != "Battlefield"
            or "target" not in whole.lower()
            or len(found) != 1
        ):
            return previous(code, build)
        start = whole.index(found[0])
        build.description = whole[whole.rfind(".", 0, start) + 1 :].strip()
        build.description = build.description[: build.description.index(".") + 1]
        try:
            return previous(code, build)
        finally:
            build.description = whole

    return read


def counter_the_cast(previous: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        if (
            build.trigger_mode != "SpellCast"
            or build.targets
            or build.chain
            and set(build.chain) != {"Sacrifice"}
            or tag(code.fields.get("target"))
            not in ("TriggeringSource", "ParentTarget")
            or not COUNTERED.search(build.description)
        ):
            return previous(code, build)
        node = Node(code.take("target"), "target")
        node.take("type")
        node.finish()
        code.expect("source_static", None)
        return "counter(Objects::TriggeredOn)"

    return read


def named_loser(previous: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        target = code.fields.get("target")
        kind = tag(target)
        if kind not in LOSERS or target != {"type": kind}:
            return previous(code, build)
        code.take("target")
        result = previous(code, build)
        if result != LOSERS[kind]:
            raise reject("effect:LoseTheGame.target", "another player")
        return result

    return read


def target_opponent_discards(previous: Reader) -> Reader:
    def read(code: Node, build: Build) -> str:
        text = build.description.lower()
        if (
            code.fields.get("target") == {"type": "Typed", "controller": "Opponent"}
            and text.count(OPPONENT_WORDS) == 1
            and "each opponent" not in text
            and not EITHER.search(text)
        ):
            code.fields["target"] = {"type": "Opponent"}
        return previous(code, build)

    return read


def said(value: object) -> object:
    """`value` without the fields Phase leaves empty."""
    if isinstance(value, dict):
        return {
            key: said(item)
            for key, item in cast(Json, value).items()
            if item is not None and item is not False and item != []
        }
    if isinstance(value, list):
        return [said(item) for item in cast(list[object], value)]
    return value


def reveal_and_discard(chain: list[Node], build: Build) -> str | None:
    """ "Target player reveals their hand and discards all nonland cards.\" """
    if len(chain) != 2:
        return None
    first, second = (said(link.fields.get("effect")) for link in chain)
    if tag(first) != "RevealHand" or tag(second) != "Discard":
        return None
    words = REVEAL_DISCARD.match(build.description)
    reveal, discard = cast(Json, first), cast(Json, second)
    if words is None:
        return None
    count = discard.get("count")
    qty = count.get("qty") if isinstance(count, dict) else None
    filtered = discard.get("filter")
    wanted: list[object] = [
        "Card",
        {"Non": "Land"} if words[2] == "nonland" else "Land",
    ]
    if (
        build.targets
        or reveal.get("target") != {"type": "Player"}
        or reveal.get("card_filter") != {"type": "None"}
        or reveal.get("reveal") is not True
        or set(reveal) - {"type", "target", "card_filter", "reveal"}
        or tag(discard.get("target")) != "DeclaredPlayer"
        or set(discard) - {"type", "target", "count", "filter"}
        or filtered != {"type": "Typed", "type_filters": wanted}
        or qty
        != {
            "type": "ZoneCardCount",
            "zone": "Hand",
            "filter": filtered,
            "scope": "ScopedPlayer",
        }
    ):
        return None
    node = Node(json.loads(json.dumps(filtered)), "effect.filter")
    node.take("type")
    _, filters = typed_filters(node, build)
    node.finish()
    spec = OPPONENT_SPEC if words[1] == "opponent" else PLAYER_TARGETS[0][0]
    build.add_target(spec)
    hand = "cards_in(Zone::Hand, &target_player(), {})"
    matching = (
        f"Filter::All(&[{', '.join(filters)}])"
        if len(filters) > 1
        else filters[0]
    )
    return (
        f"sequence(&[reveal({hand.format('Filter::Any')}), "
        f"Effect::DiscardCards({hand.format(matching)})])"
    )


CONTROLLERS.register("TargetOpponent", target_opponent)
for _kind, _wrap in (
    ("BlightEffect", controller_blights),
    ("ChangeZone", own_sentence),
    ("Counter", counter_the_cast),
    ("LoseTheGame", named_loser),
    ("Discard", target_opponent_discards),
):
    EFFECTS.readers[_kind] = _wrap(EFFECTS.reader(_kind))
# Ahead of the folds that refuse every other reveal and discard.
FOLDS.readers.insert(0, reveal_and_discard)
