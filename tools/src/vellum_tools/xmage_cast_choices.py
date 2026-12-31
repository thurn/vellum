"""Answers to XMage's casting-option questions during priority casts and cast offers."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from . import xmage_classes
from .additional_costs import replicate_taps
from .card_facts import (
    FACE_DOWN,
    FACE_DOWN_WARD,
    FREE,
    Cards,
    Json,
    Unsupported,
)
from .casting_facts import (
    EXILES_FROM_GRAVEYARD,
    GIVEN_COST,
    GIVEN_COST_FROM,
    KEYED,
    NAMED_BY_THE_CAST,
    OPTIONAL_SACRIFICE_MANY,
    REPEATED_KEYWORDS,
    SACRIFICES_ANY_NUMBER,
    UNLISTED_WAY,
)
from .given_costs import IN_THE_COST_MENU, given_keyed
from .xmage_behold import beholds, blights, reveals_up_to_one, sacrifices_to_kick
from .xmage_java import java_string
from .xmage_trace import Position

if TYPE_CHECKING:
    from .xmage import Exporter

# Additional costs whose yes-or-no question XMage skips when the cost cannot be paid: conspire
# is not asked without two untapped creatures that share a color with the spell, nor teamwork
# without creatures that have the power (see CR 702.194a), nor evidence
# without a graveyard that reaches it (see CR 701.59b), nor offering ("Offer a Goblin to cast ...?")
# without a permanent of its quality.
ASKED_ONLY_IF_PAYABLE: frozenset[str] = frozenset(
    {"Bargain", "Casualty", "Conspire", "Evidence", "Offering", "Teamwork"}
)


# "You may remove any number of +1/+1 counters from among creatures you control. This spell costs
# {2} less to cast for each": XMage announces the number as an X (`xmage_counters`).
REMOVES_COUNTERS = "RemoveCountersForReduction"


def cast_answers(
    cards: Cards, card: str, face: int = 0, costs: int = 0
) -> list[tuple[str, str | None]]:
    """For each casting option XMage asks about when the spell is cast, by `costs` bit,
    XMage's answer for paying it and for not paying it. Alternative costs share one menu,
    which XMage may omit if none is available. Additional costs such as kicker and
    offspring are yes or no. Keywords with their own cast commands need no answer. `costs` is what
    the cast pays, which says how many options that a rule gives the spell are read too.
    """
    answers: list[tuple[str, str | None]] = []
    for option in cards.casting(card, face, costs):
        keyword = cast(str, option["keyword"])
        # Repeated costs and costs paid with any number of objects have their own prompts.
        if (
            keyword in REPEATED_KEYWORDS
            or keyword in NAMED_BY_THE_CAST
            or keyword
            in (
                EXILES_FROM_GRAVEYARD,
                "ReducingExileFromHand",
                SACRIFICES_ANY_NUMBER,
                OPTIONAL_SACRIFICE_MANY,
                REMOVES_COUNTERS,
                "Assist",
            )
        ):
            answers.append(("", None))
        elif not option["alternative"]:
            answers.append(("Yes", "No"))
        elif keyword == "Alternative":
            # An alternative cost no keyword names, as Force of Will's: XMage names it by
            # its costs, "Cast with alternative cost: Pay 1 life and ...".
            cost = cast(Json, option.get("cost", {}))
            free = option.get("conditional") and not (
                cost.get("mana") or cost.get("parts")
            )
            answer = (
                "Cast without paying its mana cost"
                if free
                else "Cast with alternative cost"
            )
            answers.append((answer, "Cast with no"))
        else:
            answers.append((f"Cast with {keyword}", "Cast with no"))
    return answers


def cast_choices(
    cards: Cards,
    who: str,
    card: str,
    costs: int,
    face: int,
    *,
    at: str,
    asks_replicate: bool,
) -> list[str]:
    """The questions XMage asks about casting options during a priority cast. The opponent a
    gift is promised to comes later, as a cost (`xmage_gift.promise`)."""
    lines: list[str] = []
    if face in (FACE_DOWN, FACE_DOWN_WARD):
        return []
    given = costs & UNLISTED_WAY in (KEYED, GIVEN_COST, GIVEN_COST_FROM)
    keyed = given_keyed(cards, card, costs) if given else None
    free = given or bool(costs & FREE)
    costs &= ~UNLISTED_WAY if given else ~FREE
    options = cards.casting(card, face, costs)
    questions = cast_answers(cards, card, face, costs)
    if (
        costs >> len(questions)
        or free
        and any(
            costs & (1 << bit) and option["alternative"]
            for bit, option in enumerate(options)
        )
    ):
        raise Unsupported(f"casting option {costs:#b} of {card}")
    alternative = "Cast without paying its mana cost" if free else None
    if given:
        # A cost of mana that a rule gives the spell (`AlternativeCostSourceAbility`).
        alternative = "Cast with alternative cost"
        if keyed is not None and keyed[0] in IN_THE_COST_MENU:
            # XMage names the cost by its keyword, as it names one the card prints.
            alternative = f"Cast with {keyed[0]}"
    for bit, (paid, unpaid) in enumerate(questions):
        answer = paid if costs >> bit & 1 else unpaid
        if unpaid == "Cast with no":
            if alternative is None or costs >> bit & 1:
                alternative = answer
        elif answer:
            option = options[bit]
            keyword = cast(str, option["keyword"])
            if reveals_up_to_one(card, option):
                if not costs >> bit & 1:
                    skip = "TestPlayer.CHOICE_SKIP"
                    lines.append(f"setOptionalChoice({who}, {at}, {skip});")
            elif not costs >> bit & 1 and (
                keyword in ASKED_ONLY_IF_PAYABLE
                or sacrifices_to_kick(option)
                or beholds(option)
                or blights(option)
            ):
                # XMage asks "Bargain?" only when some permanent can be sacrificed, and
                # Vellum offers the cost only then too, so an unpaid answer may go unasked.
                lines.append(f"setOptionalChoice({who}, {at}, {java_string(answer)});")
            else:
                lines.append(f"setChoice({who}, {java_string(answer)});")
    if alternative is not None:
        lines.append(f"setCastCost({who}, {java_string(alternative)});")
    if not asks_replicate and any(
        option["keyword"] in REPEATED_KEYWORDS for option in cards.casting(card, face)
    ):
        # XMage may ask when the replicate, multikicker or squad cost alone is payable. Vellum
        # offers the choice only when the total, including the spell's base cost, is payable.
        lines.append(f'setOptionalChoice({who}, {at}, "No");')
    return lines


def pay_repeatedly(exporter: Exporter, who: str, n: int, spell: str) -> None:
    """Pay `spell`'s replicate, multikicker or squad cost `n` times. XMage's ReplicateAbility,
    KickerAbility for multikicker and SquadAbility loop `chooseUse` until the player says
    false."""
    for _ in range(n):
        exporter.emit(f"setChoice({who}, true);")
    exporter.emit(f"setChoice({who}, false);")
    # Each payment of a replicate cost that taps permanents asks which, as conspire's does.
    exporter.conspire_taps_pending += n * replicate_taps(exporter.cards, spell)


def offered_cast_choices(cards: Cards, who: str, pick: Json) -> list[str]:
    """Accept a front-face cast and choose its costs during resolution."""
    card = cast(str, pick["card"])
    if pick["face"] != 0:
        raise Unsupported(f"casting {card}'s back face from an offer")
    costs = cast(int, pick["costs"])
    extra = [
        cast(int, option["bit"])
        for option in cards.casting(card)
        if not option["alternative"]
    ]
    conditional = [
        cast(int, option["bit"])
        for option in cards.casting(card)
        if option.get("conditional") and costs >> cast(int, option["bit"]) & 1
    ]
    if costs & ~sum(1 << bit for bit in extra + conditional):
        raise Unsupported(f"casting option {costs:#b} of {card} from an offer")
    answers = cast_answers(cards, card)
    return (
        [f"setChoice({who}, true);"]
        + [f"setChoice({who}, {java_string(answers[bit][0])});" for bit in conditional]
        + [
            f"setChoice({who}, {'true' if costs >> bit & 1 else 'false'});"
            for bit in extra
        ]
    )


def plays_offer(cards: Cards, card: str | None) -> bool:
    """Whether resolving `card` offers to play a card rather than cast it, as hideaway's "you
    may play the exiled card without paying its mana cost" does: Vellum asks one pick of the
    card or none, and XMage which card to play, from the choice queue, then plays it without
    asking more. A card that plays any number of cards has XMage ask of each as it does of a
    cast."""
    if card is None or xmage_classes.uses(card, "castMultipleWithAttributeForFree("):
        return False
    return any(
        i["kind"] == "MayCast" and i.get("cast_face") == "Played"
        for i in cards.instructions(card)
    )


def splice_pick(
    exporter: Exporter, who: str, spell: str | None, card: str | None, p: Position
) -> None:
    """Vellum's pick of a card to splice onto `spell`, or Done (CR 702.47a). XMage asks "Splice
    a card?", then which card as a target, then "Splice another card?" while one more card can
    be spliced, so each pick is a yes and a card, and Done is a no. Vellum asks again exactly
    while a card can still be spliced, as XMage does."""
    if card is None:
        exporter.emit(f"setChoice({who}, false);")
        return
    exporter.emit(f"setChoice({who}, true);")
    exporter.emit(f"addTarget({who}, {java_string(p.object_name(card))});")
    if spell is not None:
        exporter.hand_cards.spliced.setdefault(spell, []).append(p.object_name(card))
