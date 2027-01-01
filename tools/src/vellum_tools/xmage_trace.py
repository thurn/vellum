"""Where each action of a scenario began, as Vellum's trace records it, for the XMage exporter
(`xmage.py`): the turn and step, the open decision, the stack and what the decision took
without asking."""

from __future__ import annotations

from collections.abc import Callable, Iterable, Sequence
from dataclasses import dataclass, field, replace
from itertools import takewhile
from typing import TYPE_CHECKING, cast

from .card_facts import ESCAPE, Cards, Json, Unsupported
from .trace_answers import xmage_as_their_own, xmage_decider
from . import xmage_classes, xmage_commander, xmage_pool
from .xmage_automatic import AutomaticTake
from .casting_facts import GRANTED_HARMONIZE
from .given_costs import escape_threshold, given_keyed
from .payment_trace import mana_taps, paying_position
from .xmage_combat import Combat as Combat
from .xmage_java import REPEATED, java_string

if TYPE_CHECKING:
    from .xmage import Exporter

# Questions with one answer, which Vellum answers silently, that XMage asks anyway: by kind,
# modes, targets (with none to choose too) and X, whose limit XMage leaves to the payment; by what the
# prompt is for (the trace's `purpose`), the permanents to tap or cards to exile for a cost.
FORCED_ASKED = ("Mode", "Target", "TargetCount", "X")
FORCED_COSTS = (
    "crew",
    "saddle",
    "station",
    "waterbend",
    "exile-cost",
    "exile-other-cost",
    "forage-cost",
    "process",
    "delve",
    "convoke",
    "improvise",
    # The one type offered where no card of the game is a planeswalker.
    "planeswalker-type",
    # The one card type that the two materials of a craft ability share.
    "card-type",
)
# Others XMage asks when the one answer stands for several identical cards.
FORCED_CHOICES = ("ChooseObject", "ChooseUpTo")
# What the prompts are for whose cards XMage asks as targets even when they are identical, as
# Brainstorm's cards to put back from a hand of Islands: their answers go in the target queue.
FORCED_TARGETS = ("put-back",)
# The purposes of the picks of creatures a spell's convoke taps, or artifacts its improvise
# taps (CR 702.51a, CR 702.126a).
TAPPED_FOR_A_SPELL = ("convoke", "improvise")


@dataclass
class Position:
    turn: int
    step: str
    decider: int | None
    kind: str | None
    # What the open decision's prompt is for: a kind says only the form of its answer.
    purpose: str | None
    stack: list[Json]
    flips: list[Json]
    taps: list[str]
    forced: list[Json]
    flashback: list[str]
    face_down: list[str]
    # How many creatures each seat controls.
    creatures: list[int]
    # At a copy of a spell's new target, the target it has now, as a pick.
    kept: Json | None = None
    # The mana permanents and spells made, in order: `source`, `color` and `restricted`.
    mana: list[Json] = field(default_factory=list)
    # Mana left in each nonempty pool, by seat in WUBRGC order.
    pools: dict[int, list[int]] = field(default_factory=dict)
    # The die rolls since the previous action began, in order: `player`, `sides` and `result`.
    rolls: list[Json] = field(default_factory=list)
    # The cards in each seat's graveyard before the cast.
    graveyard_cards: list[int] | None = None
    # The zone of the next spell or land play.
    cast_from: str | None = None
    # The owner of the card a cast offer takes, where another player's has its name too.
    cast_owner: int | None = None
    # The open decision chooses what an entering permanent copies, or a kind of counter to remove.
    enter_as_copy: bool = False
    counter_kinds: list[list[object]] = field(default_factory=list)
    # The face-down permanents cast as morphs.
    morphed: list[str] = field(default_factory=list)
    source_ref: Json | None = None
    target_ref: Json | None = None
    damage_choice: Json | None = None
    damage_split: Json | None = None
    convoke_color: str | None = None
    convoke_pair: int | None = None
    paying_objects: bool = False
    dividing_before_payment: bool = False
    sole_unless_candidate: str | None = None
    # At a choice of a permanent to sacrifice or a card to discard: the `permanents` and `cards`
    # offered, and how many picks are `left`.
    gives_up: Json | None = None
    # At a choice of one of two permanents, the names of both.
    one_of_two: list[str] | None = None
    # Soulbond's pick of the creature that just entered (`Purpose::Pair` with a count of 1).
    pairs_entering: bool = False
    mana_choices_remaining: int | None = None
    mode_max: int | None = None
    # At the number of targets of "up to that many", that many.
    target_most: int | None = None
    # The additional mana costs of a costed prompt's modes (spree), in printed order.
    mode_costs: list[str] = field(default_factory=list)
    # The pawprints of each mode, in printed order, where `mode_max` is a budget of them.
    mode_pawprints: list[int] = field(default_factory=list)
    # The printed places of modes chosen before, where only the others may be chosen.
    modes_gone: list[int] = field(default_factory=list)
    hand_picks_remaining: int | None = None
    discards_hand: int | None = None
    # At a choice of what to behold, the cards in hand offered beside permanents, and those.
    behold_hand: list[str] = field(default_factory=list)
    behold_permanents: list[str] = field(default_factory=list)
    # At the untap step's "keep-tapped" question, how many permanents it is about.
    keep_tapped: int | None = None
    offer: Json | None = None  # A door or one-of question: `count`, `doors`.
    # At a choice of any number of objects, those offered.
    choice_size: int | None = None
    surveil_look: list[str] = field(default_factory=list)
    automatic_takes: list[AutomaticTake] = field(default_factory=list)
    # At a choice of blockers: each creature's `card`, `trample` and `lethal` damage.
    combatants: list[Json] = field(default_factory=list)
    # Each flashback cost that is not its card's mana cost.
    flashback_costs: dict[str, str] = field(default_factory=dict)
    # Each renamed permanent's printed name and its name now.
    renamed: list[tuple[str, str]] = field(default_factory=list)

    def sources(self) -> Iterable[Json]:
        """The starting permanents named by this action and its automatic answers."""
        if self.source_ref:
            yield self.source_ref
        for answer in self.forced:
            if ref := cast(Json | None, answer.get("source_ref")):
                yield ref

    def supported_castings(self, cards: Cards, action: Json) -> int:
        """The casting options, if XMage can offer the cast before payment."""
        costs = cast(int, action["costs"])
        # A cost that a rule or an effect gives shares the bit of escape in its number's code.
        given = given_keyed(cards, cast(str, action["card"]), costs)
        if (
            costs & ESCAPE
            and costs != GRANTED_HARMONIZE
            and (given is None or given[0] == "Escape")
            and self.graveyard_cards is not None
            and self.graveyard_cards[cast(int, action["player"])]
            < escape_threshold(cards, costs)
        ):
            # The granted escape ability counts its other cards before payment.
            raise Unsupported(
                "escape that needs a card another cost puts in the graveyard"
            )
        return costs

    def topmost_spell(self) -> str | None:
        """The name of the highest spell on the stack, if there is one."""
        for item in reversed(self.stack):
            if cast(bool, item["spell"]):
                return cast(str, item["name"])
        return None

    def stack_wait(self, at: str, who: str, *, top: str | None = None) -> str:
        """Has `who` pass until the stack matches these counts and, if given, the top name."""
        spells = sum(1 for item in self.stack if item["spell"])
        counts = f"{at}, {who}, {spells}, {len(self.stack) - spells}"
        if top is not None:
            return f"waitStackTop({counts}, {java_string(top)});"
        return f"waitStack({counts});"

    def spell_on_top(self) -> str | None:
        """The name of the top of the stack, if it is a spell."""
        if self.stack and cast(bool, self.stack[-1]["spell"]):
            return cast(str, self.stack[-1]["name"])
        return None

    def check_simultaneous_emblem_triggers(self) -> None:
        """An emblem's triggers on one event, such as Teferi, Hero of Dominaria's for each card
        of a multiple draw, go on the stack together: XMage asks their order, which Vellum never
        asks of equivalent triggers, and an emblem names no card to answer with."""
        names = [cast(str, item["name"]) for item in self.stack if not item["spell"]]
        for name in set(names):
            if name.endswith(" Emblem") and names.count(name) > 1:
                raise Unsupported(f"ordering {name}'s simultaneous triggers")

    def new_target(
        self,
        who: str,
        pick: Json,
        player: Callable[[object], str],
        abilities: bool = False,
    ) -> list[str]:
        """The commands for `who`'s answer `pick` to a copy's new target (`kept` is the target
        it has): XMage asks whether to change each target, then for the new one
        (`StackObjectImpl.chooseNewTarget`). `player` names a seat as XMage's test does. `abilities` says the copy targets
        stack objects of either kind, so a card that is no spell on the stack names its ability.
        """
        changed = pick != self.kept
        lines = [f"setChoice({who}, {'true' if changed else 'false'});"]
        if changed and "card" in pick:
            card = cast(str, pick["card"])
            on_stack = any(i["name"] == card and i["spell"] for i in self.stack)
            name = java_string(
                self.stack_ability(card)
                if abilities and not on_stack
                else self.object_name(card)
            )
            lines.append(f"addTarget({who}, {name});")
        elif changed:
            lines.append(f"addTarget({who}, {player(pick['player'])});")
        return lines

    def object_name(self, card: str) -> str:
        """How XMage's test commands name the object `card` picks: a face-down permanent by
        XMage's stand-in for no name, and a renamed one by its name now."""
        if card in self.face_down:
            return "[face_down_creature]"
        if (name := dict(self.renamed).get(card)) is not None:
            if [n for _, n in self.renamed].count(name) > 1:
                raise Unsupported("a pick among permanents an effect gave one name")
            return name
        return card

    def stack_ability(self, source: str) -> str:
        """The name XMage's test player targets the ability of `source` on the stack by: a
        stack ability's name is "stack ability (" and its rule, which Vellum does not know, so
        only the prefix names it. With one ability on the stack the prefix is enough. With
        several, the source's name and a tab come first, which `VellumTestPlayer` matches
        against each legal ability's source; that picks one only while the source has a
        single ability on the stack, since XMage would take either of two from one source.
        """
        abilities = [
            cast(str, i["name"]) for i in self.stack if not cast(bool, i["spell"])
        ]
        if abilities == [source]:
            return "stack ability ("
        if abilities.count(source) != 1:
            raise Unsupported(
                "a target among several abilities on the stack from one source"
                if source in abilities
                else "a target among several abilities on the stack"
            )
        return f"{source}\tstack ability ("

    @staticmethod
    def of(t: Json) -> Position:
        """The position one entry of the dump's trace records. A decision one player answers
        for another who they control is the other's (`as_their_own`)."""
        return Position(
            source_ref=cast(Json | None, t.get("source_ref")),
            target_ref=cast(Json | None, t.get("target_ref")),
            damage_choice=cast(Json | None, t.get("damage_choice")),
            damage_split=cast(Json | None, t.get("damage_split")),
            combatants=cast(list[Json], t.get("combatants", [])),
            convoke_color=cast(str | None, t.get("convoke_color")),
            convoke_pair=cast(int | None, t.get("convoke_pair")),
            paying_objects=cast(bool, t.get("paying_objects", False)),
            dividing_before_payment=cast(bool, t.get("dividing_before_payment", False)),
            sole_unless_candidate=cast(str | None, t.get("sole_unless_candidate")),
            gives_up=cast(Json | None, t.get("gives_up")),
            one_of_two=cast(list[str] | None, t.get("one_of_two")),
            pairs_entering=cast(bool, t.get("pairs_entering", False)),
            mana_choices_remaining=cast("int | None", t.get("mana_choices_remaining")),
            mode_max=cast("int | None", t.get("mode_max")),
            target_most=cast("int | None", t.get("target_most")),
            mode_costs=cast("list[str]", t.get("mode_costs", [])),
            mode_pawprints=cast("list[int]", t.get("mode_pawprints", [])),
            modes_gone=cast("list[int]", t.get("modes_gone", [])),
            hand_picks_remaining=cast("int | None", t.get("hand_picks_remaining")),
            keep_tapped=cast("int | None", t.get("keep_tapped")),
            discards_hand=cast("int | None", t.get("discards_hand")),
            behold_hand=cast("list[str]", t.get("behold_hand", [])),
            behold_permanents=cast("list[str]", t.get("behold_permanents", [])),
            surveil_look=cast(list[str], t.get("surveil_look", [])),
            automatic_takes=[
                AutomaticTake.of(record)
                for record in cast(list[Json], t.get("automatic_takes", []))
            ],
            turn=cast(int, t["turn"]),
            step=cast(str, t["step"]),
            decider=cast("int | None", xmage_decider(t)),
            kind=cast("str | None", t["kind"]),
            purpose=cast("str | None", t.get("purpose")),
            stack=cast(list[Json], t["stack"]),
            flips=cast(list[Json], t["flips"]),
            rolls=cast(list[Json], t.get("rolls", [])),
            taps=mana_taps(t),
            mana=xmage_pool.priced_mana(t),
            pools=dict(cast(list[tuple[int, list[int]]], t.get("pools", []))),
            forced=[xmage_as_their_own(f, f) for f in cast(list[Json], t["forced"])],
            flashback=cast(list[str], t.get("flashback", [])),
            renamed=cast(list[tuple[str, str]], t.get("renamed", [])),
            flashback_costs=dict(cast(list[list[str]], t.get("flashback_costs", []))),
            face_down=cast(list[str], t.get("face_down", [])),
            creatures=cast(list[int], t.get("creatures", [1] * 6)),
            kept=cast("Json | None", t.get("kept")),
            graveyard_cards=cast("list[int] | None", t.get("graveyard_cards")),
            cast_from=cast("str | None", t.get("cast_from")),
            cast_owner=cast("int | None", t.get("cast_owner")),
            enter_as_copy=cast(bool, t.get("enter_as_copy", False)),
            morphed=cast(list[str], t.get("morphed", [])),
            counter_kinds=cast(list[list[object]], t.get("counter_kinds", [])),
            offer=cast("Json | None", t.get("offer")),
            choice_size=cast("int | None", t.get("choice_size")),
        )


@dataclass
class ObjectPayment:
    """The trace of a spell's convoke, improvise or delve, including its ordinary mana.

    A scripted pick precedes the taps it causes. Forced picks travel with the taps
    they caused, including at the next priority. Some taps are visible before
    the final pick, so the first tap in the trace does not end this payment.
    """

    purpose: str
    answers: list[Json]
    objects: list[tuple[str, str | None]]
    taps: list[str]
    mana: list[Json]
    delve: list[str] = field(default_factory=list)

    @staticmethod
    def after_cast(
        actions: Sequence[Json],
        trace: Sequence[Position],
        index: int,
    ) -> ObjectPayment | None:
        purposes: set[str] = set()
        answers: list[Json] = []
        objects: list[tuple[str, str | None]] = []
        taps: list[str] = []
        mana: list[Json] = []
        delve: list[str] = []

        def record(p: Position, answer: Json, purpose: str, color: str | None) -> None:
            answers.append(answer)
            pick = cast(Json, answer["pick"])
            if purpose == "delve":
                if pick["pick"] == "Card":
                    delve.append(p.object_name(cast(str, pick["card"])))
                return
            purposes.add(purpose)
            if pick["pick"] == "Card":
                name = cast(str, pick["card"])
                objects.append((p.object_name(name), color))
                picked_names.append(name)
            elif pick["pick"] != "Done":
                raise Unsupported(f"a {purpose} pick that does not name a permanent")

        picked_names: list[str] = []
        for i in range(index + 1, len(trace)):
            p = trace[i]
            taps.extend(p.taps)
            mana.extend(p.mana)
            for forced in p.forced:
                purpose = cast(str, forced.get("purpose"))
                if purpose in (*TAPPED_FOR_A_SPELL, "delve"):
                    if forced.get("convoke_pair") is not None:
                        raise Unsupported(
                            "choosing among multiple hybrid symbols with convoke"
                        )
                    record(
                        p,
                        forced,
                        purpose,
                        cast(str | None, forced.get("convoke_color")),
                    )
            if i >= len(actions):
                break
            action = actions[i]
            purpose = p.purpose
            if purpose is not None and purpose in (*TAPPED_FOR_A_SPELL, "delve"):
                if action["action"] == "Answer":
                    if p.convoke_pair is not None:
                        raise Unsupported(
                            "choosing among multiple hybrid symbols with convoke"
                        )
                    record(p, action, purpose, p.convoke_color)
                continue
            if not p.paying_objects and p.kind not in (
                "X",
                "Mode",
                "Target",
                "TargetCount",
                "PaymentPlan",
            ):
                break

        if not purposes:
            return (
                ObjectPayment("delve", answers, objects, taps, mana, delve)
                if delve
                else None
            )
        if len(purposes) != 1:
            raise Unsupported("a cast combining convoke and improvise")
        for name in picked_names:
            if name not in taps:
                raise Unsupported(f"a payment that did not record the tap of {name}")
            taps.remove(name)
        return ObjectPayment(purposes.pop(), answers, objects, taps, mana, delve)


def _resolving_abilities(
    cards: Cards, top: Json, earlier: Sequence[Json]
) -> list[Json]:
    """The abilities that the stack object `top` may be. The trace names only its source, so
    an ability is the one of that card's last activation among `earlier`, where there is one:
    a declined "learn" queued for another ability would answer the real one's questions.
    """
    name = cast(str, top["name"])
    abilities = [
        a for a in cards.abilities(name) if (a["kind"] == "Spell") == bool(top["spell"])
    ]
    if top["spell"]:
        return abilities
    for action in reversed(earlier):
        if action["action"] == "Resolve":
            break
        ability = action.get("ability")
        if action["action"] != "Activate" or action.get("card") != name:
            continue
        if isinstance(ability, dict) and "Own" in ability:
            index = f"Own {cast(Json, ability)['Own']}"
            return [a for a in abilities if a.get("index") == index]
        break
    return abilities


def waterbend_payment(
    actions: Sequence[Json], trace: Sequence[Position], index: int
) -> Position | None:
    """The position that says how the waterbend cost (CR 701.67a) of the ability at
    `actions[index]` was paid, joined over the permanents picked one at a time: the mana
    paid beside them follows the last pick, and left to XMage it could come from sources
    that a later command taps.
    """
    found = paying_position(actions, [vars(p) for p in trace], index)
    if found is None:
        return None
    at, paid = found
    return replace(
        trace[at],
        taps=cast(list[str], paid["taps"]),
        mana=cast(list[Json], paid["mana"]),
    )


def resolution_skips(exporter: Exporter, before: Position) -> Iterable[str]:
    """Supply declines that XMage can ask for even when Vellum has no choice to offer."""
    if not before.stack:
        return
    cards, at, player = exporter.cards, exporter.at(before), exporter.player
    start = exporter.index + 1
    following = exporter.trace[start] if start < len(exporter.trace) else None
    top = before.stack[-1]
    name = cast(str, top["name"])
    if cards.instruction(name, "Wish") is not None and (
        following is None or following.purpose != "wish"
    ):
        yield f'setOptionalChoice({player(top["controller"])}, {at}, "No");'
    # XMage has the owner order the cards put on the bottom "in any order" even when all are
    # alike, where Vellum asks nothing (Kaboom! revealing a library of Islands). The choices
    # are optional, as fewer are asked once cards have left the library.
    library: list[object] = []
    text = exporter.cards.oracle.get(name, "")
    if "bottom of your library in any order" in text and xmage_classes.uses(
        name, "putCardsOnBottomOfLibrary(toReveal, game, source, true)"
    ):
        players = cast(list[Json], exporter.setup["players"])
        seat = players[cast(int, top["controller"])]
        library = cast(list[object], seat.get("library", []))
    if len({str(card) for card in library}) == 1:
        reveals = next(
            (
                cast(int, cast(Json, a["pick"])["n"])
                for a in reversed(exporter.actions[: exporter.index])
                if a["action"] == "Answer" and a.get("kind") == "TargetCount"
            ),
            1,
        )
        card = java_string(cast(str, library[0]))
        for _ in range((len(library) - 1) * max(1, reveals)):
            yield f'setOptionalChoice({player(top["controller"])}, {at}, {card});'
    # XMage asks the targeted player for a card of their graveyard even when it is empty
    # (Relic of Progenitus), a choice its test player has no answer for.
    graveyards = getattr(before, "graveyard_cards", None)
    if (
        graveyards is not None
        and "exiles a card from their graveyard" in exporter.cards.oracle.get(name, "")
        and xmage_classes.uses(name, "targetPlayer.chooseTarget(")
        and xmage_classes.uses(name, "new TargetCardInGraveyard(")
    ):
        targeted = next(
            (
                cast(Json, a["pick"]).get("player")
                for a in reversed(exporter.actions[: exporter.index])
                if a["action"] == "Answer" and a.get("kind") == "Target"
            ),
            None,
        )
        if targeted is not None and graveyards[cast(int, targeted)] == 0:
            raise Unsupported(
                f"XMage's test player cannot answer {name}'s choice from an empty graveyard"
            )
    # XMage's learn asks whether to reveal a Lesson and then whether to discard a card to draw
    # one, where Vellum asks nothing when it has neither to offer.
    # The spell of a permanent resolves without it; its triggered ability is what learns.
    abilities = _resolving_abilities(cards, top, exporter.actions[: exporter.index])
    learns = any(
        any(i["kind"] == "Learn" for i in cast(list[Json], a.get("instructions", [])))
        for a in abilities
    )
    if learns and (following is None or following.purpose != "learn"):
        for _ in range(2):
            yield f'setOptionalChoice({player(top["controller"])}, {at}, "No");'
    # XMage asks whether to pay a "you may pay" of mana alone even of a player who cannot
    # pay it (`DoIfCostPaid`), where Vellum asks nothing (CR 118.3).
    # The payment is in the object on the stack: a permanent spell with a triggered ability
    # that offers one (Springheart Nantuko's landfall) is not asked as the spell resolves.
    step = getattr(before, "step", None)
    may_pay = next(
        (
            i
            for a in abilities
            if step is None or a.get("trigger_step") in (None, step)
            for i in cast(list[Json], a.get("instructions", []))
            if i["kind"] == "MayPay"
        ),
        None,
    )
    # An ability can ask for another choice before offering its payment.
    decisions = list(
        takewhile(
            lambda p: p.kind != "Priority" and p.stack == before.stack,
            (exporter.trace[i] for i in range(start, len(exporter.trace))),
        )
    )
    triggered = [a for a in abilities if a["kind"] == "Triggered"]
    may_pay_abilities = [
        a
        for a in abilities
        if any(
            i["kind"] == "MayPay" for i in cast(list[Json], a.get("instructions", []))
        )
    ]
    # A trace stack entry does not name which triggered ability is resolving. When a card also
    # has triggered abilities without MayPay, do not emit a declined optional payment if the
    # resolution asked another question, or it could hijack that question.
    all_may_pay = not triggered or len(may_pay_abilities) == len(triggered)
    if (
        may_pay is not None
        and may_pay.get("player") == "You"
        and not cast(Json, may_pay.get("cost") or {}).get("parts")
        and not any(
            p.purpose in ("may-pay", "unless-pays", "unless-pays-life")
            for p in decisions
        )
        and (all_may_pay or not decisions)
    ):
        yield f'setOptionalChoice({player(top["controller"])}, {at}, "No");'
    # A trigger that is optional for the cards it takes from exile (`EntersBattlefieldTriggeredAbility`
    # with its `optional`) asks whether to use it even where there are too few, and Vellum doesn't.
    paid = cast(Json, (may_pay or {}).get("cost") or {}).get("parts")
    if (
        may_pay is not None
        and any(
            part.get("action") == "Process" for part in cast(list[Json], paid or [])
        )
        and (following is None or following.purpose != "may")
    ):
        yield f'setOptionalChoice({player(top["controller"])}, {at}, "No");'
    if not cards.search_by_each_player(name):
        return
    if (
        start < len(exporter.actions)
        and exporter.actions[start].get("kind") == "ChooseUpTo"
    ):
        return
    if following is None:
        raise Unsupported("a search by each player who lost objects, at the end")
    for seat, (old_count, count) in enumerate(
        zip(before.creatures, following.creatures)
    ):
        if count < old_count:
            yield f"addTarget({player(seat)}, TestPlayer.TARGET_SKIP);"


@dataclass(frozen=True)
class CastTarget:
    # Keep the original answer so the exporter can mark it taken by identity.
    answer: Json
    target_ref: Json | None


def cast_targets(
    actions: Sequence[Json], trace: Sequence[Position], index: int
) -> list[CastTarget]:
    """The target choices following this cast, or the choices Vellum made without asking.
    Where the spell resolves at once and changes another's target, the new target that
    follows is no target of the cast."""
    first = index + 1
    if first < len(trace) and trace[first].purpose in REPEATED:
        first += 1
    answers: list[CastTarget] = []
    for i, action in enumerate(actions[first:], first):
        if action["action"] != "Answer" or action["kind"] not in (
            "Target",
            "TargetCount",
        ):
            break
        if trace[i].purpose == "change-target":
            break
        answers.append(CastTarget(action, trace[i].target_ref))
    if first + len(answers) < len(trace):
        for forced in trace[first + len(answers)].forced:
            if forced["kind"] != "Target" or forced.get("purpose") == "change-target":
                break
            answers.append(
                CastTarget(forced, cast(Json | None, forced.get("target_ref")))
            )
    return answers


def resolved_above(
    trace: list[Position],
    index: int,
    at: str,
    who: str,
    split_second: Callable[[str], bool],
) -> list[str]:
    """XMage looks for the spell anywhere on the stack. If the response came after
    an ability or a split second spell above it resolved, that test alone would let
    the response happen before the ability, or while split second forbids it."""
    p = trace[index]
    spell = p.topmost_spell()
    now = {cast(str, i["name"]) for i in p.stack}
    locked = spell is not None and any(
        any(i["name"] == spell for i in q.stack)
        and any(
            i["spell"] and i["name"] not in now and split_second(cast(str, i["name"]))
            for i in q.stack
        )
        for q in trace[:index]
    )
    after_ability = spell is not None and any(
        q.kind == "Priority" and q.stack[:-1] == p.stack and not q.stack[-1]["spell"]
        for q in trace[:index]
    )
    if not (locked or after_ability):
        return []
    return [p.stack_wait(at, who)]
