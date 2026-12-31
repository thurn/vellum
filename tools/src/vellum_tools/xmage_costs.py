"""The XMage exporter's answers to a choice of costs that XMage asks and Vellum settles
itself, as "blight 2 or pay {1}" where only blight can be paid, and the text of the cost an
activated ability starts with, which XMage's `activateAbility` matches."""

from __future__ import annotations

import re
from dataclasses import replace
from typing import TYPE_CHECKING, cast

from .additional_costs import escape_exiles_permanent
from .card_facts import EFFECT_WORDS, Cards, Json, Unsupported
from .keyword_costs import alternate_crew_power
from .mana_symbols import cost_text, equip_line
from . import xmage_classes, xmage_guards, xmage_pool
from .payment_trace import announced_x
from .xmage_java import java_string

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


# A granted ability's effect can start with its reference to itself, as `"{T}: This creature
# deals 1 damage"`, so `SELF_REFERENCE`, which needs a space before it, would miss it.
GRANTED_SELF_REFERENCE: re.Pattern[str] = re.compile(r"\b[Tt]his \w+")


def taps_others(cards: Cards, card: str, how: str, index: int) -> bool:
    """Whether the ability's cost taps permanents its player chooses, as "Tap an untapped
    Desert you control" does."""
    ability = cards.ability(card, how, index) or {}
    parts = cast(list[Json], cast(Json, ability.get("cost") or {}).get("parts", []))
    return alternate_crew_power(parts) is not None or any(
        p["action"] == "Tap" and p.get("of") == "Chosen" for p in parts
    )


def without_cost_taps(paid: Position) -> Position:
    """`paid` with only the taps that made mana. One that made none paid the cost's tap
    (CR 602.2b), which XMage pays itself; replayed as a tap for mana it would leave nothing
    untapped for the cost."""
    makers = {m["source"] for m in paid.mana}
    return replace(paid, taps=[t for t in paid.taps if t in makers])


def settled_forage(exporter: Exporter, action: Json) -> None:
    """XMage asks "Forage or pay {B}?" wherever its player can forage. Where Vellum did not
    ask, for its player could not pay the mana too, what it exiled or sacrificed says yes.
    """
    paid = False
    for at in range(exporter.index + 1, len(exporter.trace)):
        position = exporter.trace[at]
        if position.purpose == "cost-choice":
            return
        purposes = [f.get("purpose") for f in position.forced] + [position.purpose]
        paid = paid or any(p in ("exile-cost", "sacrifice") for p in purposes)
        if position.kind == "Priority":
            break
    if paid:
        exporter.emit(f"setChoice({exporter.player(action['player'])}, true);")


def settled_first_cost(exporter: Exporter, action: Json, p: Position) -> None:
    """XMage's `OrCost` asks "Blight N or pay {M}?" wherever a creature can be blighted, and
    "Sacrifice or pay {M}?" wherever one can be sacrificed. Vellum asks only where both can
    be paid: where it did not ask and took the first, answer yes. Its own answer, where it
    asked, follows the cast. For behold and reveal costs, XMage asks only if a matching
    object exists. The trace can omit that choice, so the answer may go unused."""
    card, face = cast(str, action["card"]), cast(int, action["face"])
    first = exporter.cards.first_cost(card, face)
    if first == "Exile":
        settled_forage(exporter, action)
        return
    blights = first == "PutCounters" and p.creatures[cast(int, action["player"])] > 0
    optional = first in ("Behold", "Reveal")
    if not blights and not optional and first != "Sacrifice":
        return
    sacrificed = False
    for at in range(exporter.index + 1, len(exporter.trace)):
        position = exporter.trace[at]
        purposes = {answer.get("purpose") for answer in position.forced}
        if at < len(exporter.actions) and exporter.actions[at]["action"] == "Answer":
            purposes.add(position.purpose)
        if "cost-choice" in purposes:
            return
        sacrificed = sacrificed or "sacrifice" in purposes
        if position.kind == "Priority":
            break
    who = exporter.player(action["player"])
    if optional:
        exporter.emit(f'setOptionalChoice({who}, {exporter.at(p)}, "Yes");')
    elif blights or sacrificed:
        exporter.emit(f"setChoice({who}, true);")


def prepare_cast_costs(exporter: Exporter, action: Json, p: Position) -> None:
    """Queue answers XMage asks before it pays the spell's additional costs."""
    settled_first_cost(exporter, action, p)
    _cast_object_costs(exporter, action, p)


def _cast_object_costs(exporter: Exporter, action: Json, p: Position) -> None:
    """XMage reads the targets of these cost objects through its choice queue.
    The exile reduction also asks how many cards to use, before looking at the picks.
    A `SacrificeXTargetCost` announces X before reading the sacrificed permanents.
    """
    card, face = cast(str, action["card"]), cast(int, action["face"])
    faces = exporter.cards.faces.get(card, [])
    parts = (
        cast(list[Json], faces[face].get("additional_cost", []))
        if 0 <= face < len(faces)
        else []
    )
    sacrifice = any(
        part.get("action") == "Sacrifice" and part.get("of") == "Chosen"
        for part in parts
    )
    sacrifice_x = sacrifice and xmage_classes.uses(card, "SacrificeXTargetCost")
    exile = any(
        option["keyword"] == "ReducingExileFromHand"
        for option in exporter.cards.casting(card, face)
    )
    escape = escape_exiles_permanent(
        exporter.cards, card, face, cast(int, action["costs"])
    )
    if not (sacrifice or exile or escape):
        return

    exiled = 0
    sacrificed = 0
    announced_x = False
    seat = action["player"]
    for i in range(exporter.index + 1, len(exporter.trace)):
        position = exporter.trace[i]
        answers = [(a, a.get("purpose")) for a in position.forced]
        if i < len(exporter.actions) and exporter.actions[i]["action"] == "Answer":
            answers.append((exporter.actions[i], position.purpose))
        for answer, purpose in answers:
            if answer["player"] != seat:
                continue
            pick = cast(Json, answer["pick"])
            if exile and purpose == "exile-cost":
                if pick["pick"] == "Card":
                    exiled += 1
                    exporter.cost_choices.add(id(answer))
                elif pick["pick"] == "Done":
                    exporter.taken.add(id(answer))
            if answer["kind"] == "X":
                announced_x = True
            # XMage reads the permanent and then the graveyard cards from the one queue.
            if (
                escape
                and purpose in ("exile-cost", "exile-other-cost")
                and pick["pick"] == "Card"
            ):
                exporter.cost_choices.add(id(answer))
            if sacrifice and purpose == "sacrifice" and pick["pick"] == "Card":
                sacrificed += 1
                exporter.cost_choices.add(id(answer))
        if position.kind == "Priority":
            break
    who = exporter.player(seat)
    if sacrifice_x and not announced_x:
        if sacrificed == 0:
            exporter.emit(f'setOptionalChoice({who}, {exporter.at(p)}, "X=0");')
        else:
            exporter.emit(f'setChoice({who}, "X={sacrificed}");')
    if exile:
        exporter.emit(f"setCastExileCount({who}, {exiled});")


def queue_cast_cost_choice(exporter: Exporter, action: Json, p: Position) -> bool:
    """Replay a spell's chosen cost object at the point in the trace where it was picked."""
    if id(action) not in exporter.cost_choices:
        return False
    card = cast(str, cast(Json, action["pick"])["card"])
    if action.get("purpose", p.purpose) == "sacrifice":
        card = p.object_name(card)
    who = exporter.player(action["player"])
    exporter.emit(f"setChoice({who}, {java_string(card)});")
    return True


def ability_text(cards: Cards, card: str, how: str, index: int) -> str | None:
    """The start of an activated ability's rule text in XMage, which `activateAbility`
    matches (`Cards.ability_text`). XMage's rule text of unearth, embalm and eternalize
    starts with the keyword and its cost, "Unearth {B}", where its Oracle text's reminder
    says what the ability does. An equip ability with a quality is named by its whole line,
    "Equip legendary creature {3}" (CR 702.6c), which also tells apart a card's several
    equip lines."""
    ability = cards.ability(card, how, index) or {}
    if keyword := ability.get("graveyard_keyword"):
        cost = cast(Json, ability.get("cost", {}))
        mana = cost.get("mana", "")
        # A cost with more than mana before the card exiles itself is written after a
        # dash, "Eternalize &mdash; {3}{U}{U}, Discard a card.".
        if mana and len(cast(list[Json], cost.get("parts", []))) > 1:
            return f"{keyword} &mdash; {mana}"
        return f"{keyword} {mana}"
    text = cards.ability_text(card, how, index) or granted_text(
        cards, card, how, ability
    )
    # XMage writes "Unless an opponent pays {2}, gain control ..." the other way round, so
    # only the cost starts both texts.
    if text is not None and ": Unless " in text:
        return text.partition("Unless ")[0]
    if text is not None and text.startswith("Equip "):
        paragraphs = cards.paragraphs(cards.written_on(card, how))
        return equip_line(paragraphs, text, lone_quality=True) or text
    return text


def granted_text(cards: Cards, card: str, how: str, ability: Json) -> str | None:
    """The start of the text of an ability one card grants, which its Oracle text says in
    quotation marks: `Equipped creature has "{1}, {T}: Tap target creature. ..."`. XMage's
    rule text of the granted ability is what the marks enclose."""
    if how != "Granted" or ability.get("kind") != "Activated":
        return None
    cost = cast(Json, ability.get("cost", {}))
    parts = cast(list[Json], cost.get("parts", []))
    text = cost_text(ability, cost, parts)
    if text is not None and any(p.get("of") == "Granter" for p in parts):
        return text
    if text is None or not text.endswith(":"):
        return None
    quoted = [
        p.partition(f'"{text} ')[2]
        for p in cards.paragraphs(cards.written_on(card, how))
        if f'"{text} ' in p
    ]
    if len(quoted) != 1:
        return None
    # The marks can close before the paragraph ends, as before Witches' Eye's reminder text.
    enclosed = quoted[0].partition('"')[0]
    effect = GRANTED_SELF_REFERENCE.split(enclosed, maxsplit=1)[0]
    first = effect.partition(". ")[0].rstrip(".")
    return " ".join([text, *first.split()[:EFFECT_WORDS]])


def first_repeat(exporter: Exporter, who: str, resolving: str) -> list[str]:
    """The yes to XMage's question before the first turn of a process that Vellum asks only
    whether to repeat. Ad Nauseam's first reveal is mandatory, and XMage's class asks about
    it as it asks about each repeat, with `while (controller.chooseUse(`."""
    if not xmage_classes.uses(resolving, "while (controller.chooseUse("):
        return []
    before = exporter.index - 1
    if before >= 0 and exporter.trace[before].purpose == "repeat":
        return []
    return [f"setChoice({who}, true);"]


def unasked_soulshift(exporter: Exporter, resolving: str, answer: str) -> bool:
    """Whether `answer` is a yes to returning a card with soulshift, which XMage does not ask:
    its `SoulshiftAbility` omits `optional = true`, so it always returns the targeted Spirit
    card. A no is refused in a random scenario and stays visible in the others. Only where
    `resolving` has soulshift and no other `may` clause outside reminder text.
    """
    oracle = exporter.faces.oracle.get(resolving, "")
    if re.search(r"(?m)^Soulshift \d+\b", oracle) is None:
        return False
    rules = re.sub(r"\([^)]*\)", "", oracle).lower()
    if re.search(r"\bmay\b", rules) is not None:
        return False
    if answer == "No" and xmage_guards.is_random(exporter):
        raise Unsupported("declining soulshift, which XMage never asks about")
    return answer == "Yes"


def puts_hand_card_by_choice(cards: Cards, source: str | None) -> bool:
    """Whether XMage's class for `source`, a card or one of its faces, uses
    `PutCardFromHandOntoBattlefieldEffect`, which reads the hand card from the choice queue
    (`setChoice`) rather than the target queue (`addTarget`, as `ShowAndTellEffect` does), or
    has the player choose the card in the same way itself.
    """
    if source is None:
        return False
    # XMage has one class for a card, named by its front face.
    whole = [c for c in cards.shapes if source in {f["name"] for f in cards.faces[c]}]
    card = whole[0] if whole else source
    return any(
        xmage_classes.uses(card, code)
        for code in (
            "PutCardFromHandOntoBattlefieldEffect",
            "target.choose(outcome, controller.getId()",
            "player.choose(Outcome.PutCardInPlay, target, source, game)",
            "player.choose(Outcome.PutCreatureInPlay, player.getHand(), target",
        )
    )


def puts_hand_card_without_asking(exporter: Exporter, source: str | None) -> bool:
    """Whether XMage's class for `source`, or for a card spliced onto it, asks which card of
    the hand with no yes or no first, as `PutCardIntoPlayWithHasteAndSacrificeEffect` does.
    """
    if source is None:
        return False
    names = [source, *exporter.hand_cards.spliced.get(source, [])]
    return any(
        xmage_classes.uses(name, marker)
        for name in names
        for marker in (
            "PutCardIntoPlayWithHasteAndSacrificeEffect",
            # "You may exile a card from your hand", asked as a choice of up to one card.
            "choose(Outcome.PlayForFree, player.getHand(), target",
        )
    )


def crew_picks(
    exporter: Exporter,
    who: str,
    p: Position,
    *,
    alternate: bool = False,
    teamwork: bool = False,
) -> None:
    """Queue the creatures tapped for crew, saddle or teamwork, then an optional stop.

    Vellum can finish once the picks have enough power. XMage keeps offering untapped
    creatures while any remain.
    """
    at = exporter.index + 1
    picked = False
    while at < len(exporter.actions):
        position = exporter.trace[at]
        answer = exporter.actions[at]
        if (
            teamwork
            and not picked
            and answer["action"] == "Answer"
            and answer["kind"] in ("Target", "TargetCount")
        ):
            # Spell targets are announced before costs are paid and have their own queue.
            at += 1
            continue
        if alternate:
            # XMage asks whether to use the alternate cost, even when tapping cannot pay.
            # Vellum only asks when both costs are legal. In either case the next pick
            # identifies the permanent losing a counter, including a forced pick.
            if answer.get("kind") == "Mode" and position.purpose == "cost-choice":
                exporter.taken.add(id(answer))
                if cast(Json, answer["pick"])["n"] == 0:
                    exporter.emit(f"setChoice({who}, false);")
                at += 1
                continue
            counter = next(
                (
                    f
                    for f in position.forced
                    if f.get("purpose") == "remove-counters-among"
                ),
                None,
            )
            if (
                answer.get("kind") == "ChooseObject"
                and position.purpose == "remove-counters-among"
            ):
                counter = answer
            if counter is not None:
                card = cast(str, cast(Json, counter["pick"])["card"])
                exporter.emit(f"setChoice({who}, true);")
                exporter.emit(
                    f"setChoice({who}, {java_string(position.object_name(card))});"
                )
                exporter.taken.add(id(counter))
                return
        # A pick with one possible answer, which Vellum makes without asking (CR 702.122a),
        # belongs to the position after it.
        picks = [f for f in position.forced if f.get("purpose") in ("crew", "saddle")]
        # A creature tapped past the power needed, or the end of those, is an "up to" choice.
        scripted = answer["action"] == "Answer" and (
            answer.get("kind") == "ChooseObject"
            and (not teamwork or position.purpose == "crew")
            or answer.get("kind") == "ChooseUpTo"
            and position.purpose in ("crew", "saddle")
        )
        if scripted:
            picks.append(answer)
            exporter.taken.add(id(answer))
        for pick in picks:
            card = cast(Json, pick["pick"]).get("card")
            if isinstance(card, str):
                name = java_string(position.object_name(card))
                exporter.emit(f"setChoice({who}, {name});")
                exporter.taken.add(id(pick))
                picked = True
        if not scripted:
            break
        at += 1
    if picked:
        exporter.emit(
            f"setOptionalChoice({who}, {exporter.at(p)}, TestPlayer.CHOICE_SKIP);"
        )


def settled_x(exporter: Exporter, who: str) -> None:
    """The X of an ability whose cost settles it, as "Sacrifice a creature you control with mana
    value X". Vellum asks for the creature, and XMage for the number first, unless 0 is the only
    number. The trace says it at the next position where the creature is chosen."""
    for position in exporter.trace[exporter.index + 1 :]:
        if not position.stack:
            return
        x = position.stack[-1].get("settled_x")
        if x is None:
            continue
        if x == 0:
            at = exporter.at(position)
            exporter.emit(f'setOptionalChoice({who}, {at}, "X=0");')
        else:
            exporter.emit(f'setChoice({who}, "X={x}");')
        return


def unasked_x(exporter: Exporter, who: str) -> None:
    """The X of turning a permanent face up when its player can pay for no X but 0. Vellum asks
    nothing then, and XMage asks for the number all the same. The X is noted as one that is
    announced is, since the ability that triggers may count its targets by it."""
    later = exporter.actions[exporter.index + 1 :]
    answer = next((a for a in later if a["action"] != "Assert"), None)
    if answer is None or answer["action"] != "Answer" or answer.get("kind") != "X":
        exporter.announced_x = 0
        exporter.emit(f'setChoice({who}, "X=0");')


PAYS_AT_PRIORITY = ("Cast", "Activate", "TurnFaceUp", "Unlock")
"""The actions whose cost XMage pays as it carries them out, so that the answers about paying
life for it are queued before the command."""


def phyrexian_answer(exporter: Exporter) -> int | None:
    """How many symbols of the cost at hand are paid with life: what the player answered, or
    the one answer there was where a rule lets life pay for a color's symbols, which the trace
    records. None where Vellum neither asked nor recorded it. Taxes can add to the mana, so the
    mana alone does not say."""
    for i in range(exporter.index + 1, len(exporter.trace)):
        for forced in exporter.trace[i].forced:
            if forced.get("purpose") == "phyrexian-cost":
                return cast(int, cast(Json, forced["pick"])["n"])
        if i >= len(exporter.actions):
            return None
        action = exporter.actions[i]
        if action["action"] not in ("Answer", "Assert"):
            return None
        if (
            action["action"] == "Answer"
            and exporter.trace[i].purpose == "phyrexian-cost"
        ):
            return cast(int, cast(Json, action["pick"])["n"])
    return None


def life_in_resolution(exporter: Exporter, action: Json) -> None:
    """The answer `action` to how many symbols of a cost to pay with life, where an effect that
    resolves asks for the cost: a yes for each to XMage's "Pay 2 life instead of {B}?". The cost of
    a player's own action was answered before its command ([`phyrexian_life`])."""
    for i in range(min(exporter.index, len(exporter.actions)) - 1, -1, -1):
        previous = exporter.actions[i]["action"]
        if previous in PAYS_AT_PRIORITY:
            return
        if previous not in ("Answer", "Assert"):
            break
    who = exporter.player(action["player"])
    for _ in range(cast(int, cast(Json, action["pick"])["n"])):
        exporter.emit(f"setChoice({who}, true);")


def mana_spent(floating_before: int, mana: list[Json], floating_after: int) -> int:
    """The mana a payment put toward its cost: what floated and what the sources in `mana`
    made, less what still floats and what the sources' own costs took, as a filter's does.
    """
    made = sum(cast(int, m.get("amount", 1)) for m in mana)
    taken = sum(sum(price) for price in xmage_pool.tap_prices(mana))
    return floating_before + made - floating_after - taken


def pays_phyrexian_later(exporter: Exporter) -> bool:
    """Whether a later cast or activation is of a card with a Phyrexian symbol."""
    return any(
        a["action"] in ("Cast", "Activate")
        and "/P}"
        in exporter.faces.mana_cost.get(cast(str, a.get("card")), "")
        + exporter.faces.oracle.get(cast(str, a.get("card")), "")
        for a in exporter.actions[exporter.index + 1 :]
    )


def phyrexian_life(exporter: Exporter, who: str, cost: str) -> None:
    """A yes for each mana symbol Vellum paid with life (CR 107.4f: "a cost that
    can be paid either with one mana of its color or by paying 2 life"): as many as the player
    said, or as the mana paid falls short of the cost. XMage asks of each symbol; the harness answers no.
    A cost with no Phyrexian symbol has such an answer where a rule lets life pay for a color's
    symbols, as K'rrik, Son of Yawgmoth's does.
    """
    symbols = re.findall(r"\{([^}]*)\}", cost)
    symbols = [s for s in symbols if s != "T"]  # an activation cost's {T}
    phyrexian = sum(symbol.endswith("/P") for symbol in symbols)
    with_life = phyrexian_answer(exporter)
    if not phyrexian:
        for _ in range(with_life or 0):
            exporter.emit(f"setChoice({who}, true);")
        return
    if with_life is None:
        x = announced_x(exporter.actions, exporter.index) if "X" in symbols else 0
        total = sum(int(s) if s.isdigit() else x if s == "X" else 1 for s in symbols)
        paid_at = exporter.payment()
        seat = cast(int, exporter.actions[exporter.index]["player"])
        paid = sum(exporter.trace[exporter.index].pools.get(seat, []))
        if paid_at is not None:
            floating_after = sum(paid_at.pools.get(seat, []))
            paid = mana_spent(paid, paid_at.mana, floating_after)
        with_life = min(phyrexian, max(0, total - paid))
    # XMage takes the next queued answer, so a yes queued for a later cost would be taken
    # here without a no ahead of it (Birthing Pod cast with mana, then activated with life).
    if "X" not in symbols and pays_phyrexian_later(exporter):
        for _ in range(phyrexian - with_life):
            exporter.emit(f"setChoice({who}, false);")
    colors = {symbol for symbol in symbols if symbol.endswith("/P")}
    if len(colors) > 1 and 0 < with_life < phyrexian:
        raise Unsupported("a choice of which Phyrexian mana symbols to pay with life")
    choice = f"setChoice({who}, true);"
    if "X" in symbols:
        # XMage announces X before asking how to pay each Phyrexian symbol.
        at = exporter.at(exporter.trace[exporter.index])
        choice = f'setOptionalChoice({who}, {at}, "Yes");'
    for _ in range(with_life):
        exporter.emit(choice)


def free_cycling(exporter: Exporter, who: str, card: str, p: Position) -> None:
    """Answer XMage's optional "Pay {0} to cycle?" prompt under New Perspectives or Gavi when Vellum
    forced {0} without a cost-choice prompt (such as Cycling {X}{1}{U} with no mana)."""
    card_oracle = exporter.cards.oracle.get(exporter.cards.printed_name(card), "")
    paid = exporter.payment()
    no_mana_paid = paid is None or (not paid.taps and not paid.mana)
    has_mana_cycling = bool(
        re.search(r"Cycling\s+(?!\{0\})(?:\{[^}]+\})+", card_oracle)
    )
    has_free_cycling = any(
        offer in " ".join(o.lower().split())
        for o in exporter.cards.oracle.values()
        for offer in (
            "pay {0} rather than pay cycling costs",
            # Gavi, Nest Warden: XMage asks for the first card cycled each turn alone.
            "pay {0} rather than pay the cycling cost of the first card",
        )
    )
    next_purpose = (
        exporter.trace[exporter.index + 1].purpose
        if exporter.index + 1 < len(exporter.trace)
        else None
    )
    if (
        no_mana_paid
        and has_mana_cycling
        and has_free_cycling
        and next_purpose != "cost-choice"
    ):
        exporter.emit(f'setOptionalChoice({who}, {exporter.at(p)}, "Yes");')


def free_power_up(exporter: Exporter, who: str, p: Position) -> None:
    """Answer XMage's optional "Pay {0} to power-up instead?" prompt under Advancing the Spirit when
    Vellum paid {0} without a cost-choice prompt, as it does for a cost of mana alone.
    """
    paid = exporter.payment()
    if paid is not None and (paid.taps or paid.mana):
        return
    following = exporter.trace[exporter.index + 1 : exporter.index + 2]
    offered = any(
        "pay {0} rather than pay the power-up cost" in " ".join(o.lower().split())
        for o in exporter.cards.oracle.values()
    )
    if offered and all(step.purpose != "cost-choice" for step in following):
        exporter.emit(f'setOptionalChoice({who}, {exporter.at(p)}, "Yes");')


def offered_free(
    exporter: Exporter, who: str, card: str, p: Position, text: str
) -> None:
    """Answer whether to pay {0} rather than the cost of the activated ability `text`."""
    if text.startswith("Cycling"):
        free_cycling(exporter, who, card, p)
    elif text.startswith("Power-up"):
        free_power_up(exporter, who, p)
