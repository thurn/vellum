"""XMage test commands for choosing casting costs and replaying payments."""

from __future__ import annotations

import re
from collections.abc import Callable
from typing import TYPE_CHECKING, cast

from .payment_mana import made_by
from .card_facts import (
    FACE_DOWN,
    FACE_DOWN_WARD,
    FREE,
    Cards,
    Json,
    Unsupported,
)
from . import xmage_guards
from .casting_facts import (
    EXILES_FROM_GRAVEYARD,
    GIVEN_COST,
    GIVEN_COST_FROM,
    NAMED_BY_THE_CAST,
    OPTIONAL_SACRIFICE_MANY,
    REPEATED_KEYWORDS,
    SACRIFICES_ANY_NUMBER,
    UNLISTED_WAY,
)
from .given_costs import given_keyed
from .mana_symbols import (
    split_mana_ability,
    SYMBOLS,
    has_priced_mana,
    life_tap_text,
    made_for_taps,
    priced_mana_text,
    sacrifice_tap_text,
    tap_text,
    untapped_taps,
)
from .xmage_behold import beholds, blights, reveals_up_to_one, sacrifices_to_kick
from .xmage_guards import refuse_exhaust_mana
from .xmage_java import REPEATED, java_string
from .xmage_mana_choice import combination_amounts
from .xmage_tap_colors import (
    MANA_SYMBOLS,
    added_basic_land_colors,
    asks_any_color,
    counted_mana_text,
    described_tap_text,
    extra_any_color_choices,
    extra_type_choices,
    gives_every_basic_land_type,
    reflected_tap,
    sacrificed_bundle_text,
)
from .xmage_tap_order import feeding_prices, prices_with_a_choice, spending
from .xmage_trace import ObjectPayment, Position

if TYPE_CHECKING:
    from .xmage import Exporter


# How the ability of a source that makes mana of a commander's colors ends.
COMMANDER_IDENTITY = "in your commander's color identity"


def mana_can_trigger(cards: Cards, made: Json) -> bool:
    """Whether the recorded mana can come from an ability that sacrifices or deals damage."""
    abilities = cards.abilities(cast(str, made["source"]))
    return sacrifice_tap_text(abilities, made) is not None or any(
        ability["kind"] == "Mana"
        and made["color"]
        in cast(list[str], cast(Json, ability.get("produces", {})).get("colors", []))
        and any(
            effect["kind"] == "DealDamage"
            for effect in cast(list[Json], ability.get("instructions", []))
        )
        for ability in abilities
    )


class Payments:
    """Each player's scripted payments and whether XMage picked sources for them."""

    def __init__(
        self, cards: Cards, player_cards: dict[str, set[str]] | None = None
    ) -> None:
        self.cards = cards
        self.player_cards: dict[str, set[str]] = player_cards or {}
        # Players whose earlier payments were left to XMage (`pay`), so their untapped
        # sources may differ from Vellum's when paying another cost.
        self.left_to_xmage: set[str] = set()
        # Whether the last payment tapped each of its sources by name for the mana Vellum
        # made, which says all its "PaymentPlan" answer does.
        self.as_made = False
        # Where to float mana for a cast offered by this resolution.
        self.resolve_at: tuple[int, str, int] | None = None

    def for_cast(
        self,
        who: str,
        payment: ObjectPayment,
        mana_text: Callable[[str, Json], str | None] | None = None,
    ) -> str:
        """Attach exact source activations and any object picks to the preceding cast."""
        cost = f"{payment.purpose} payment"
        if who in self.left_to_xmage:
            raise Unsupported(f"{cost} after XMage chose the mana sources")
        if self.cards.change_land_types() and payment.taps:
            raise Unsupported(f"{cost} with changed land types")
        mana = list(payment.mana)
        sources: list[str] = []
        for name in payment.taps:
            made = made_by(name, mana)
            text = (mana_text or self.cards.made_text)(name, made)
            if text is None and payment.purpose == "mana":
                text = sacrifice_tap_text(self.cards.abilities(name), made)
            if text is None or made["restricted"]:
                raise Unsupported(f"{cost} with an unreplayable tap of {name}")
            color = java_string(cast(str, made["color"]))
            amount = cast(int, made["amount"])
            chooses_color = str(asks_which_color(text)).lower()
            sources.append(
                f"new ManaTap({java_string(name)}, {java_string(text)}, {color}, "
                f"{amount}, {chooses_color})"
            )
        if mana:
            raise Unsupported(f"{cost} with mana from outside the recorded taps")
        objects = [
            f"new ObjectTap({java_string(name)}, {java_string(color) if color else 'null'})"
            for name, color in (
                [(card, None) for card in payment.delve]
                if payment.purpose == "delve"
                else payment.objects
            )
        ]
        self.as_made = True
        return (
            f"setCastPayment({who}, {java_string(payment.purpose.capitalize())}, "
            f"new ManaTap[] {{{', '.join(sources)}}}, new ObjectTap[] {{{', '.join(objects)}}});"
        )

    def for_triggering_cast(
        self, who: str, before: Position, paid: Position | None
    ) -> str | None:
        """Keep a mana source's trigger above the spell by tapping it during the cast."""
        if paid is None or not paid.taps or len(paid.stack) <= len(before.stack) + 1:
            return None
        if not xmage_guards.has_tapped_for_mana_trigger(
            self.cards, paid.taps
        ) and not any(mana_can_trigger(self.cards, made) for made in paid.mana):
            return None
        return self.for_cast(who, ObjectPayment("mana", [], [], paid.taps, paid.mana))

    def float_for_offer(
        self,
        who: str,
        at: str,
        offer: Position,
        paid: Position | None,
        lines: list[str],
    ) -> None:
        """Float recorded mana in the same step before the resolving object offers the cast."""
        self.as_made = False
        if paid is None or not paid.mana:
            return
        resolve_at = self.resolve_at
        if resolve_at is None or resolve_at[:2] != (offer.turn, offer.step):
            raise Unsupported(
                "paying for an offered cast outside a scripted resolution"
            )
        commands = self.pay(who, at, False, list(paid.taps), list(paid.mana), None)
        before = resolve_at[2]
        lines[before:before] = commands
        self.resolve_at = (offer.turn, offer.step, before + len(commands))

    def float_for_unless(self, exporter: Exporter, who: str, asked: Position) -> None:
        """Float the mana Vellum paid at `asked`, where `who` accepted a cost that prevents
        an effect ("unless you pay {1}"), before the resolution that asks for it, so XMage
        taps no source of its own. An inexact payment stays XMage's to make. So does "you may
        pay {1}", but not "you may pay {X}": XMage's player taps nothing for an {X}. There the
        answer after the yes is X, and the payment follows it.
        """
        answer = exporter.index + 1
        asks_x = answer < len(exporter.trace) and exporter.trace[answer].kind == "X"
        if asks_x and (
            exporter.actions[exporter.index].get("purpose", asked.purpose) == "may-pay"
        ):
            answer += 1
        self.as_made = False
        paid = exporter.trace[answer : answer + 1]
        at = self.resolve_at
        if (
            not paid
            or not paid[0].taps
            or at is None
            or at[:2] != (asked.turn, asked.step)
            # The trigger would resolve before the ability that asks for this payment.
            or xmage_guards.has_tapped_for_mana_trigger(self.cards, paid[0].taps)
        ):
            return
        try:
            commands = self.as_made_taps(
                who, exporter.at(asked), paid[0].taps, paid[0].mana
            )
        except Unsupported:
            return
        index = at[2] - exporter.lines[at[2] - 1].startswith("resolveTop(")
        # A priority pass scripted before this resolution resolves the object already, so
        # the mana must float before that pass.
        before = index
        while exporter.lines[before - 1].startswith("passPriority("):
            before -= 1
        if before < index and exporter.lines[before - 1].startswith("resolveTop("):
            index = before - 1
        exporter.lines[index:index] = commands
        self.resolve_at = (*at[:2], at[2] + len(commands))

    def pay(
        self,
        who: str,
        at: str,
        stack: bool,
        taps: list[str],
        mana: list[Json],
        source: str | None,
    ) -> list[str]:
        """The commands that replay `who`'s payment at `at` (XMage's turn and step), which
        tapped `taps` and made `mana`, by each source's name and mana ability, excluding
        `source`, an activated ability's own tap. XMage usually pays when the stack is occupied
        (`stack`) or the exporter cannot replay how a source made its mana. Sacrificing a
        source for mana of any color needs a choice the trace doesn't record.
        """
        self.as_made = False
        taps = taps + [
            cast(str, m["source"])
            for m in mana
            for _ in range(
                untapped_taps(self.cards.abilities(cast(str, m["source"])), m)
            )
        ]
        refuse_exhaust_mana(self.cards, taps)
        if any(map(self.cards.sacrificed_for_mana_of_any_color, taps)):
            raise Unsupported("a payment with mana whose color XMage asks")
        restricted = any(map(self.cards.restricted_mana, taps))
        if stack and restricted:
            raise Unsupported("a payment with restricted mana onto a stack")
        triggers = xmage_guards.has_tapped_for_mana_trigger(self.cards, taps)
        if restricted and triggers:
            # Restricted mana is replayed only by tapping before the cast, when the
            # tap's trigger would resolve ahead of the spell.
            raise Unsupported("a payment with restricted mana and a tap trigger")
        if stack or triggers:
            if who in self.left_to_xmage and taps:
                raise Unsupported(
                    "a payment after one XMage chose the sources of, onto a stack"
                )
            # Even when Vellum tapped a fixed source, XMage can pick a different
            # land and ask for a color. Replay the recorded taps unless doing so
            # would put a trigger on the stack before the action it pays for.
            if taps and any(
                asks_any_color(self.cards, t)
                for t in self.player_cards.get(who, set()).union(taps)
            ):
                if not triggers:
                    if source in taps:
                        taps.remove(source)
                    return self.as_made_taps(who, at, taps, mana)
                raise Unsupported(
                    "a payment XMage chooses the sources of, with a source that asks "
                    "for a color"
                )
            if taps and not triggers:
                # XMage's own choice can tap more or other sources than Vellum did.
                named = [t for t in taps if t != source]
                try:
                    return self.as_made_taps(who, at, named, mana)
                except Unsupported:
                    pass
            if taps:
                self.require_no_mana_type_prompt(who)
                self.left_to_xmage.add(who)
            return []
        if source in taps:
            taps.remove(source)
        if not taps:
            return []
        if restricted:
            return self.as_made_taps(who, at, taps, mana)
        land_types_change = self.cards.change_land_types()
        grants_mana = any(
            g["kind"] == "Mana" for _, gs in self.cards.grants for g in gs
        )
        if who not in self.left_to_xmage and (
            land_types_change
            or grants_mana
            or any(
                self.cards.mana_choice(t) or reflected_tap(self.cards.paragraphs(t))
                for t in taps
            )
            # A source with no plain mana text (Mox Diamond's "one mana of any color") makes XMage
            # ask for its color, which the trace's mana answers.
            or self.asks_color_unscripted(taps, mana)
            or any(map(self.cards.counter_mana, taps))
            # A tap with a mana cost names the colors that pay it.
            or any("spent" in m for m in mana)
            # XMage's own payment never sacrifices a land for its mana.
            or any(
                sacrifice_tap_text(self.cards.abilities(str(m["source"])), m)
                for m in mana
            )
        ):
            try:
                return self.as_made_taps(
                    who, at, taps, list(mana), grants_mana=grants_mana
                )
            except Unsupported:
                pass
        priced_count = sum(
            1
            for name in taps
            if name not in self.cards.modal_back
            and has_priced_mana(self.cards.abilities(name))
        )
        if priced_count >= 2:
            raise Unsupported(
                "a payment chaining several priced mana abilities, which XMage cannot solve"
            )
        if land_types_change or any(map(self.cards.mana_choice, taps)):
            # A filter land among the sources needs mana from another source of the payment
            # for its own cost. Scripting each tap was refused above (Gaea's Cradle's
            # mana has no ability text to name), and left to itself XMage's payment can
            # fail to feed the filter land, so the cast is not found as playable (seed 69
            # of the generated games: Island and Mystic Gate and Gaea's Cradle for
            # Arcane Proxy's prototype cost).
            if priced_count and len(taps) > 1:
                raise Unsupported(
                    "a payment through a filter land and a source with no ability text "
                    "to tap it by, which XMage cannot solve"
                )
            if who in self.left_to_xmage:
                raise Unsupported("a payment after one XMage chose the sources of")
            self.require_no_mana_type_prompt(who)
            self.left_to_xmage.add(who)
            return []
        lines: list[str] = []
        colors = {
            name: iter(
                [
                    cast(str, m["color"])
                    for m in mana
                    if m["source"] == name
                    for _ in range(cast(int, m.get("amount", 1)))
                ]
            )
            for name in taps
        }
        for name, produced in zip(taps, made_for_taps(taps, mana), strict=True):
            text = self.cards.mana_text(name)
            if text is None and name not in self.cards.modal_back:
                text = described_tap_text(
                    self.cards.abilities(name), self.cards.paragraphs(name)
                )
            if text is None and name not in self.cards.modal_back:
                text = priced_mana_text(
                    self.cards.abilities(name), self.cards.paragraphs(name)
                )
            if (
                text is None
                and len(produced) == 1
                and name not in self.cards.modal_back
            ):
                # XMage can split a dual land's mana ability by color, including a tap
                # that also pays life. Leaving out that tap can leave the player extra life.
                text = self.cards.made_text(name, produced[0]) or life_tap_text(
                    self.cards.abilities(name), produced[0], self.cards.paragraphs(name)
                )
            if text is not None:
                if who in self.left_to_xmage:
                    # XMage paid an earlier spell with sources of its own choosing, and may
                    # have tapped the one Vellum tapped here, so the command would fail or not
                    # depending on which it chose.
                    raise Unsupported(
                        "a payment tapping a source by name after one XMage chose the "
                        "sources of"
                    )
                lines.append(self.cards.tap_source(at, who, name, text))
                if asks_which_color(text):
                    # A priced source of any color, as Helionaut's, asks which.
                    color = produced[0]["color"] if produced else None
                    if color not in (None, "Colorless"):
                        lines.append(f"setChoice({who}, {java_string(str(color))});")
                for choice in extra_type_choices(name, text, mana):
                    lines.append(f"setChoice({who}, {java_string(choice)});")
                lines.extend(combination_amounts(who, name, text, mana))
                for choice in extra_any_color_choices(self.cards, name, text, produced):
                    lines.append(f"setChoice({who}, {java_string(choice)});")
                if text.endswith(COMMANDER_IDENTITY):
                    # XMage asks which color only where the player's commanders have two or
                    # more between them.
                    color = java_string(next(colors[name]))
                    lines.append(f"setOptionalChoice({who}, {at}, {color});")
        return lines

    def asks_color_unscripted(self, taps: list[str], mana: list[Json]) -> bool:
        """Whether a source of `taps` has no plain mana text but makes mana of any color, which
        XMage asks the color of and the trace's `mana` answers."""
        try:
            made = [
                made_by(t, list(p)) for t, p in zip(taps, made_for_taps(taps, mana))
            ]
        except Unsupported:
            return False
        return any(
            self.cards.mana_text(t) is None
            and t not in self.cards.modal_back
            and self.cards.made_text(t, m) is not None
            for t, m in zip(taps, made, strict=True)
        )

    def require_no_mana_type_prompt(self, who: str) -> None:
        """Refuses a payment XMage chooses the sources of when `who` has a source that asks a
        mana type. XMage taps whichever sources it picks, which varies from run to run. If it
        picks that one, the script has no choice to answer the prompt, and the next queued
        choice answers it instead, failing the scenario on some runs. So does a Treasure,
        which XMage may sacrifice on one run and keep on the next."""
        if any(
            name.endswith(" Token")
            and self.cards.sacrificed_for_mana_of_any_color(name)
            for name in self.cards.faces
        ):
            raise Unsupported(
                "a payment XMage chooses the sources of, beside a Treasure it could "
                "sacrifice"
            )
        if self.asks_mana_type(who):
            raise Unsupported(
                "a payment XMage chooses the sources of, with a source that asks "
                "for a mana type"
            )

    def asks_mana_type(self, who: str) -> bool:
        """Whether `who` has a source that XMage asks a mana type of when it taps the source
        itself (one making mana of any type another land could produce, with two or more
        types among `who`'s lands). A payment XMage chooses the sources of can tap it, and
        the script has no choice to answer the prompt."""
        names = self.player_cards.get(who, set())
        return any(_any_type_mana(self.cards, n) for n in names) and (
            _multiple_land_mana_types(self.cards, names)
        )

    def as_made_taps(
        self,
        who: str,
        at: str,
        taps: list[str],
        mana: list[Json],
        *,
        grants_mana: bool = False,
    ) -> list[str]:
        """The commands that tap each of `taps` for the mana the trace records it made, among
        `mana`: its mana ability by text, and the color of mana of any color, which XMage
        asks. Left to XMage, a payment could tap Cavern of Souls for colorless mana where
        Vellum spent its restricted mana, and the spell could be countered."""
        if who in self.left_to_xmage:
            raise Unsupported(
                "a payment with restricted mana after one XMage chose the sources of"
            )
        land_types_change = self.cards.change_land_types()
        lines: list[str] = []
        added_colors = (
            added_basic_land_colors(self.cards) if land_types_change else set()
        )
        every_basic = land_types_change and gives_every_basic_land_type(self.cards)
        fed = feeding_prices(taps, mana, self.cards.snow)
        # Each price names the colors that pay it where other mana floats too: a source that
        # fed it may make more, as Boros Garrison's {R}{W}, and so may an earlier price.
        chosen = prices_with_a_choice(fed)
        for index, (name, produced) in enumerate(fed):
            made = made_by(name, list(produced))
            # One tap of a restricted source records an entry for each mana, and the text of
            # its ability names them all, which tells Steelswarm Operator's "{T}: Add
            # {U}{U}" from its "{T}: Add {U}".
            if made["restricted"] and all(
                m["color"] == made["color"] and m["restricted"] for m in produced
            ):
                units = sum(cast(int, m.get("amount", 1)) for m in produced)
                made = {**made, "amount": units}
            color = cast(str, made["color"])
            paragraphs = self.cards.paragraphs(name)
            single = (
                len(produced) == 1
                and made.get("amount", 1) == 1
                and not made["restricted"]
            )
            fixed = "{T}: Add " + SYMBOLS[color]
            printed_fixed = any(
                a["kind"] == "Mana" and tap_text(a) == fixed
                for a in self.cards.abilities(name)
            )
            if (
                single
                and not land_types_change
                # Plaza of Harmony's own "{T}: Add {C}" makes mana no Gate has to produce.
                and not printed_fixed
                and (reflected := reflected_tap(paragraphs))
            ):
                lines.append(
                    f"tapReflectedMana({at}, {who}, {java_string(name)}, "
                    f"{java_string(reflected)}, {java_string(color)});"
                )
                continue
            if not (single and (printed_fixed or color in added_colors)) and (
                counted := self.cards.counted_removal_made(name, list(produced))
            ):
                # A recorded single unit may use a free tap even beside a storage ability.
                text, number = counted
                lines.append(self.cards.tap_source(at, who, name, text))
                lines.append(f'setChoice({who}, "X={number}");')
                continue
            paid = any("spent" in m for m in produced)
            # Crypt of Agadeem's "{T}: Add {B}" makes what its "{2}, {T}: Add {B} for each
            # black creature card" can, and the trace says that no mana paid for this tap.
            free = single and printed_fixed and not paid
            priced = (
                None if free else self.cards.priced_made_text(name, produced, paid=paid)
            )
            # A mana price or a matched fixed bundle identifies the printed ability
            # even when the land has gained a basic land type.
            if priced is not None and (
                not land_types_change
                or priced.startswith("{T}: Add ")
                or any("spent" in m for m in produced)
            ):
                colors = [
                    cast(str, m["color"])
                    for m in produced
                    for _ in range(cast(int, m.get("amount", 1)))
                ]
                text = (
                    split_mana_ability(priced, colors) if " or " in priced else priced
                )
                line = self.cards.tap_source(at, who, name, text)
                lines.append(spending(line, produced) if index in chosen else line)
                if priced.endswith("any color"):
                    lines.append(f"setChoice({who}, {java_string(colors[0])});")
                continue
            # A type change may have removed a land's printed ability, so prefer a
            # matching granted ability when replaying such a payment.
            text = self.cards.made_text(name, made, grants_first=land_types_change)
            if land_types_change and (
                bundle := sacrificed_bundle_text(paragraphs, produced)
            ):
                # A gained basic land type makes one mana, so the land's own ability made these.
                lines.append(self.cards.tap_source(at, who, name, bundle))
                continue
            own_grant = any(
                card in self.player_cards.get(who, set())
                for card, _ in self.cards.grants
            )
            if not land_types_change and not own_grant and len(produced) == 1:
                # `made_text` can't tell the amount of Gaea's Cradle's own mana, and would
                # name an opponent's grant in its place.
                text = counted_mana_text(self.cards, name, made) or text
            if land_types_change and not own_grant and _any_type_mana(self.cards, name):
                text = "{T}: Add one mana of any type"
            if land_types_change and not grants_mana:
                # The type changer could be in another zone. A fixed tap can match
                # the trace even when the source has several printed mana abilities.
                fixed_one_mana = text == fixed and (
                    printed_fixed or self.cards.taps_for_one_mana(name)
                )
                # "Any color" holds whatever types a land gains (`tapChangedMana`).
                if not fixed_one_mana and text != self.cards.mana_text(name):
                    text = text if (text or "").endswith("any color") else None
            elif text is None:
                text = self.cards.other_mana_text(name, made)
                if text is None and len(produced) == 1:
                    text = counted_mana_text(self.cards, name, made)
                # Gemstone Caverns' one ability names colorless mana first and another
                # color only under its counter.
                whole = (
                    priced_mana_text(
                        self.cards.abilities(name), self.cards.paragraphs(name)
                    )
                    or ""
                )
                if text is None and whole.startswith("{T}: Add {C}. "):
                    text = whole if made["color"] == "Colorless" else None
                if text is None:
                    text = described_tap_text(self.cards.abilities(name), paragraphs)
                if text is None and _any_type_mana(self.cards, name):
                    text = "{T}: Add one mana of any type"
                # A land of a type chosen as it entered has that type's mana ability.
                if text is None and made["color"] != "Colorless":
                    if any(
                        "choose a basic land type" in p.lower()
                        for p in self.cards.paragraphs(name)
                    ):
                        text = fixed
            if (
                text is None
                and land_types_change
                and not made["restricted"]
                and made.get("amount", 1) == 1
                and color in added_colors
            ):
                text = fixed
            if text is None:
                raise Unsupported(f"tapping {name} for mana no ability text names")
            life_tap = life_tap_text(self.cards.abilities(name), made, paragraphs)
            any_color = text == "{T}: Add one mana of any color"
            # A modal land's matching tap may be on its other face. A mana grant
            # listed in the scenario can also be absent or inactive when we pay.
            grant_or_printed = (
                grants_mana
                and single
                and not paid
                and color != "Colorless"
                and (
                    any_color
                    and life_tap is not None
                    or text == fixed
                    and self.cards.shapes.get(name) == "Modal"
                )
            )
            if (
                grant_or_printed
                or land_types_change
                and (
                    text.endswith("any color")
                    # XMage gives such a land one ability for mana of any color in place of the
                    # ones of its basic land types.
                    or (every_basic and text == fixed and color != "Colorless")
                )
            ):
                priced = life_tap or priced_mana_text(
                    self.cards.abilities(name), paragraphs
                )
                lines.append(
                    f"tapChangedMana({at}, {who}, {java_string(name)}, "
                    f"{java_string(SYMBOLS[color])}, {java_string(color)}, "
                    f"{java_string(priced or '')});"
                )
                continue
            # XMage finds an ability by the start of its text, and "{T}: Add {U}" also
            # starts "{T}: Add {U}{U}", so it would ask which. The period ends the first.
            several = sum(
                a["kind"] == "Mana" and bool(a.get("restricted"))
                for a in self.cards.abilities(name)
            )
            ends = "." if made["restricted"] and several > 1 else ""
            # A gained land type's "{T}: Add {G}" also starts the card's own "{T}: Add {G}
            # for each creature you control", which would make another amount.
            if (
                land_types_change
                and made.get("amount", 1) == 1
                and any(
                    p.startswith(text + " for each ")
                    for p in self.cards.paragraphs(name)
                )
            ):
                ends = "."
            lines.append(self.cards.tap_source(at, who, name, text + ends))
            if (asks_which_color(text) and made["color"] != "Colorless") or (
                text.endswith("any type")
                and _multiple_land_mana_types(
                    self.cards, self.player_cards.get(who, set())
                )
            ):
                lines.append(
                    f"setChoice({who}, {java_string(cast(str, made['color']))});"
                )
            lines.extend(combination_amounts(who, name, text, mana))
            for choice in extra_any_color_choices(self.cards, name, text, produced):
                lines.append(f"setChoice({who}, {java_string(choice)});")
        self.as_made = True
        return lines


def asks_which_color(text: str) -> bool:
    """Whether XMage asks the color once as it activates the mana ability of `text`, as
    "{T}: Add one mana of any color" or "{T}: Add X mana of any one color, where X is".
    """
    return text.endswith("any color") or "mana of any one color" in text


def _any_type_mana(cards: Cards, source: str) -> bool:
    """Whether `source` has a mana ability making mana of any type another permanent could
    produce, whose color XMage asks with a choice prompt when two or more types exist.
    """
    return any("any type that" in p for p in cards.paragraphs(source))


def _multiple_land_mana_types(cards: Cards, names: set[str]) -> bool:
    """Whether the cards in `names` together have mana abilities producing more than one
    type of mana (so XMage prompts for a mana type choice on an `_any_type_mana` land).
    """
    colors: set[str] = set()
    for name in names:
        for a in cards.abilities(name):
            if a["kind"] != "Mana":
                continue
            produces = cast(Json, a.get("produces", {}))
            colors.update(cast(list[str], produces.get("colors", [])))
        for p in cards.paragraphs(name):
            if "{T}: Add " in p:
                for sym, col in MANA_SYMBOLS.items():
                    if sym in p:
                        colors.add(col)
    return len(colors) > 1


# Additional costs whose yes-or-no question XMage skips when the cost cannot be paid: conspire
# is not asked without two untapped creatures that share a color with the spell, nor teamwork
# without creatures that have the power (see CR 702.194a), nor evidence
# without a graveyard that reaches it (see CR 701.59b), nor offering ("Offer a Goblin to cast ...?")
# without a permanent of its quality.
ASKED_ONLY_IF_PAYABLE: frozenset[str] = frozenset(
    {"Bargain", "Casualty", "Conspire", "Evidence", "Offering", "Teamwork"}
)


def cast_answers(
    cards: Cards, card: str, face: int = 0
) -> list[tuple[str, str | None]]:
    """For each casting option XMage asks about when the spell is cast, by `costs` bit,
    XMage's answer for paying it and for not paying it. Alternative costs share one menu,
    which XMage may omit if none is available. Additional costs such as kicker and
    offspring are yes or no. Keywords with their own cast commands need no answer.
    """
    answers: list[tuple[str, str | None]] = []
    for option in cards.casting(card, face):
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
    given = costs & UNLISTED_WAY in (GIVEN_COST, GIVEN_COST_FROM)
    keyed = given_keyed(cards, card, costs) if given else None
    free = given or bool(costs & FREE)
    costs &= ~UNLISTED_WAY if given else ~FREE
    questions = cast_answers(cards, card, face)
    if (
        costs >> len(questions)
        or free
        and any(
            costs & (1 << bit) and option["alternative"]
            for bit, option in enumerate(cards.casting(card, face))
        )
    ):
        raise Unsupported(f"casting option {costs:#b} of {card}")
    alternative = "Cast without paying its mana cost" if free else None
    if given:
        # A cost of mana that a rule gives the spell (`AlternativeCostSourceAbility`).
        alternative = "Cast with alternative cost"
        if keyed is not None and keyed[0] == "Evoke":
            # `GainEvokeAbilityEffect` names the cost by its keyword, as a printed evoke does.
            alternative = "Cast with Evoke"
    for bit, (paid, unpaid) in enumerate(questions):
        answer = paid if costs >> bit & 1 else unpaid
        if unpaid == "Cast with no":
            if alternative is None or costs >> bit & 1:
                alternative = answer
        elif answer:
            option = cards.casting(card, face)[bit]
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
