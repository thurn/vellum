"""What the oracle exporters (`xmage.py`, `forge.py`) need to know of a scenario's cards, read
from each card in `vellum_scenario dump`. Each exporter derives how its oracle asks
for choices from the face's abilities, costs, casting options and restrictions.
"""

from __future__ import annotations

import json
import re
from collections.abc import Iterable, Sequence
from itertools import pairwise
from typing import cast

from . import oracle_names
from .casting_facts import ESCAPE as ESCAPE
from .casting_facts import FACE_DOWN as FACE_DOWN
from .casting_facts import FREE as FREE
from .casting_facts import FACE_DOWN_WARD, cards_taken, casting_bit, casting_options
from .xmage_rule_text import EFFECT_WORDS as EFFECT_WORDS, rule_text
from .mana_symbols import (
    STATION_SYMBOL,
    before_short_name,
    granted_life_text,
    SELF_REFERENCE,
    SYMBOLS,
    limit_prefix,
    sacrifice_tap_text,
    priced_ability_text,
    priced_made_text,
    counted_removal_made,
    restricted_life_text,
    removes_counter,
    split_color_tap,
    tap_text,
    variable_tap_text,
)
from .lent_facts import lender
from .oracle_errors import Unsupported as Unsupported
from .payment_trace import CAST_CHOICES as CAST_CHOICES
from .payment_trace import payment_position as payment_position
from .trace_answers import as_their_own as as_their_own
from .trace_answers import printed_mode as printed_mode
from .scenario_names import named_cards as named_cards
from .scenario_names import token_combat_facts as token_combat_facts
from .ward_facts import counters_unless_mana

Json = dict[str, object]
DESIGNATIONS = ("Monarch", "Initiative", "CitysBlessing")

# The instructions whose choices of cards XMage takes from the target queue, where Vellum asks
# them as choices: a library search, the cards put back on a library, and the creatures that
# bolster and populate choose (which are targets in neither engine).
CHOICES_AS_TARGETS = ("Search", "PutBack", "Fateseal", "Bolster", "Populate")

# Separate from sacrifice picks: the answer is a permanent that stays on the battlefield.
KEEP_BY_TYPE = "keep-by-type"
SEARCH_PURPOSES = ("search", "search-pair", "search-different-names")
_SPELL_TARGET_KINDS = ("Spell", "SpellOrPermanent", "SpellOrTriggeredAbility")


class Cards:
    """The descriptions of the cards one scenario names, looked up by card or face name."""

    def __init__(self, described: Json, oracle: dict[str, str] | None = None) -> None:
        self.shapes: dict[str, str] = {}
        # Each face by its own name, and every face of a card by the card's name.
        self.faces: dict[str, list[Json]] = {}
        # The card each face belongs to, and whether it is a modal card's back face: one
        # that is cast or played as itself, not transformed into.
        self.modal_back: set[str] = set()
        # The abilities each card that grants any grants, with the card's name.
        self.grants: list[tuple[str, list[Json]]] = []
        for name, card in sorted(described.items()):
            facts = cast(Json, card)
            shape = cast(str, facts.get("shape", ""))
            self.shapes[name] = shape
            faces = cast(list[Json], facts["faces"])
            self.faces[name] = faces
            for i, face in enumerate(faces):
                face_name = cast(str, face["name"])
                self.faces.setdefault(face_name, [face])
                if i > 0 and (
                    shape == "Modal" or not shape and not face.get("transformed")
                ):
                    self.modal_back.add(face_name)
            granted = [g for f in faces for g in cast(list[Json], f.get("grants", []))]
            if granted:
                self.grants.append((name, granted))
        # Each face's Oracle text by face name, from the card store.
        self.oracle: dict[str, str] = oracle or {}
        self.mana_costs: dict[str, str] = {}  # Set by the Forge exporter.
        # The cards under each merged permanent, by the permanent's name, from the top of the
        # pile down (`track_merges`).
        self.piles: dict[str, list[str]] = {}

    def card_of(self, face: str) -> str:
        """The name of the card `face` is a face of, which names XMage's class for it: a back
        face has no class of its own."""
        for name, faces in self.faces.items():
            if len(faces) > 1 and any(f["name"] == face for f in faces):
                return name
        return face

    def track_merges(self, actions: Sequence[Json]) -> None:
        """Follow the mutate casts of a scenario's `actions` to know which cards are under
        each merged permanent: a Cast paying the mutate cost, its Target answer and its
        YesNo answer, yes for over (CR 702.140c). Over, the permanent takes the caster's name
        and the target and the cards under it go under; under, the caster goes beneath the
        target's pile. A cast whose target Vellum chose without asking is not followed.
        """
        caster: str | None = None
        target: str | None = None
        for action in actions:
            kind = action.get("action")
            if kind == "Cast":
                card = cast(str, action["card"])
                bit = self.casting_bit(card, "Mutate", cast(int, action["face"]))
                mutates = bit is not None and cast(int, action["costs"]) >> bit & 1
                caster, target = (card, None) if mutates else (None, None)
            elif caster is not None and kind == "Answer":
                pick = cast(Json, action["pick"])
                if action["kind"] == "Target" and target is None:
                    target = cast("str | None", pick.get("card"))
                elif action["kind"] == "YesNo" and target is not None:
                    if pick["pick"] == "Yes":
                        self.piles[caster] = [target] + self.piles.pop(target, [])
                    else:
                        self.piles.setdefault(target, []).append(caster)
                    caster = None

    def ability_card(self, card: str, ability: object) -> tuple[str, str, int]:
        """The card whose face has the ability a scenario activates of the permanent `card`
        as `ability`, `{how: index}`, with how and index on that card: an ability of a card
        under a merged permanent, `{"Merged": [place, i]}`, is that card's own ability `i`
        (CR 702.140e), and `{"Lent": [row, k]}` is the `lender`'s. Any other is as given.
        """
        ((how, index),) = cast(Json, ability).items()
        if how == "Lent":
            # The other face of its own card lends nothing: craft is on the front face of a
            # permanent that borrows the abilities of its materials.
            others = [n for n in self.shapes if self.card_of(n) != self.card_of(card)]
            return lender(card, others, self.abilities, self.grants)
        if how != "Merged":
            return card, how, cast(int, index)
        place, i = cast(list[int], index)
        pile = self.piles.get(card, [])
        if place >= len(pile):
            raise Unsupported(f"no card {place} under {card}")
        return pile[place], "Own", i

    def abilities(self, name: str, face: int | None = None) -> list[Json]:
        faces = self.faces.get(name, [])
        selected = faces if face is None else faces[face : face + 1]
        return [
            a
            for f in selected
            # A face with keywords alone, as Gurmag Angler's delve, lists no abilities.
            for a in cast(list[Json], f.get("abilities", []))
        ]

    def combination_colors(self, name: str) -> list[int]:
        """The colors `name`'s "mana in any combination of" offers, where not all five."""
        found = self.instruction(name, "AddManaInAnyCombination") or {}
        return cast("list[int]", found.get("colors", []))

    def instructions(self, name: str, face: int | None = None) -> list[Json]:
        return [
            i
            for a in self.abilities(name, face)
            for i in cast(list[Json], a.get("instructions", []))
        ]

    def instruction(self, name: str, kind: str, face: int | None = None) -> Json | None:
        """The first instruction of `kind` among what `name`'s abilities do."""
        return next(
            (i for i in self.instructions(name, face) if i["kind"] == kind), None
        )

    def divided_total(self, name: str, face: int | None = None) -> int | None:
        for i in self.instructions(name, face):
            if isinstance(total := i.get("divided"), int):
                return total
        return None

    def ability(self, card: str, how: str, index: int) -> Json | None:
        """The ability a scenario activates as `{how: index}`."""
        if how == "Own":
            wanted = f"Own {index}"
            return next((a for a in self.abilities(card) if a["index"] == wanted), None)
        if how == "Granted" and len(self.grants) == 1:
            granted = self.grants[0][1]
            return granted[index] if index < len(granted) else None
        return None

    @staticmethod
    def escape_spell(card: str, costs: int) -> tuple[str, int]:
        """The spell XMage casts for a Cast of `card` paying `costs`, and the options left:
        with the escape an effect grants, its EscapeAbility, "<card> with Escape"."""
        if not costs & ESCAPE:
            return card, costs
        if costs != ESCAPE:
            raise Unsupported(f"escape with another casting option of {card}")
        return f"{card} with Escape", 0

    @staticmethod
    def tap_source(at: str, who: str, card: str, text: str) -> str:
        """Tell XMage to activate the mana ability on `card` that starts with `text`."""
        # XMage writes the source a cost removes a counter from as "{this}".
        text = re.sub(r"( counters? from) [Tt]his \w+:", r"\1 {this}:", text)
        text = SELF_REFERENCE.sub(lambda _: f" {card}", before_short_name(text, card))
        # XMage finds no permanent called "Barad-dûr", so a name is written as it spells it.
        quoted = [
            json.dumps(oracle_names.xmage_spelling(t), ensure_ascii=False)
            for t in (card, text)
        ]
        return f"tapSource({at}, {who}, {quoted[0]}, {quoted[1]});"

    def instant_mana_text(self, card: str, how: str, index: int) -> str | None:
        """The first cost part of a mana ability activated only at priority, as Lion's Eye
        Diamond's "Discard your hand, Sacrifice this artifact: ... Activate only as an
        instant.", which starts its text in XMage. None for any other ability."""
        ability = self.ability(card, how, index)
        if ability is None or ability["kind"] != "Mana":
            return None
        cost = cast(Json, ability.get("cost", {}))
        parts = cast(list[Json], cost.get("parts", []))
        if not parts or parts[0]["action"] != "DiscardHand":
            return None
        return "Discard your hand"

    def tap_mana_text(self, card: str, how: str, index: int) -> str | None:
        """The text selecting a mana ability that costs only tapping its source. Use the
        mana symbols for a fixed product, or the shared prefix for a single ability whose
        product depends on the game."""
        ability = self.ability(card, how, index)
        if ability is None or ability["kind"] != "Mana":
            return None
        source = self.written_on(card, how)
        tap_add = [p for p in self.paragraphs(source) if p.startswith("{T}: Add ")]
        if how == "Own" and (
            variable := variable_tap_text(self.abilities(card), self.paragraphs(source))
        ):
            return variable
        text = tap_text(ability, self.abilities(card), tap_add)
        offers = [p for p in tap_add if " or " in p]
        if text is None or any(text[-3:] in p for p in offers):
            return None
        return text

    def refuse_limited_mana(self, card: str, how: str, index: int) -> None:
        """Refuses an exhaust mana ability, which XMage writes as an ability that uses the stack,
        as a mana ability never does (CR 605.3b)."""
        ability = self.ability(card, how, index)
        if ability is not None and ability["kind"] == "Mana" and limit_prefix(ability):
            raise Unsupported("an exhaust mana ability, which XMage puts on the stack")

    def priced_activation_text(self, card: str, how: str, index: int) -> str | None:
        ability = self.ability(card, how, index)
        if ability is None:
            return None
        return priced_ability_text(ability, self.paragraphs(self.written_on(card, how)))

    def priced_made_text(
        self, source: str, made: list[Json], *, paid: bool = False
    ) -> str | None:
        """The text of the priced mana ability of `source` that made `made`. Where the trace
        says a mana price was `paid`, that may be an ability `source` grants itself, as a
        Planet's station symbol does: its own "{T}: Add {G}" makes the same mana for free.
        """
        if source in self.modal_back:
            return None
        abilities = self.abilities(source)
        paragraphs = self.paragraphs(source)
        if paid:
            for card, granted in self.grants:
                if card == source:
                    abilities = [*abilities, *granted]
        return priced_made_text(abilities, paragraphs, made)

    def counted_removal_made(
        self, source: str, made: list[Json]
    ) -> tuple[str, int] | None:
        """The text of the ability of `source` that made `made` for a number of counters, and
        that number (`mana_symbols.counted_removal_made`)."""
        if source in self.modal_back:
            return None
        return counted_removal_made(
            self.abilities(source), self.paragraphs(source), made
        )

    def written_on(self, card: str, how: str) -> str:
        """The card whose Oracle text has the ability a scenario activates of `card` as
        `{how: index}`: `card` itself for its own, or the one card that grants abilities for a
        granted one, as Thespian's Stage's copy of an Island has the Stage's ability."""
        if how == "Granted" and len(self.grants) == 1:
            return self.grants[0][0]
        return card

    def ability_text(self, card: str, how: str, index: int) -> str | None:
        """The start of an activated or loyalty ability's text in XMage, which its
        `activateAbility` matches, or None where the exporter cannot say it."""
        return rule_text(self, card, how, index)

    def crafts(self, card: str) -> bool:
        """Whether `card` has a craft ability (CR 702.167a), whose cost exiles materials
        from among its controller's permanents and graveyard cards."""
        return any(a.get("craft") for a in self.abilities(card)) if card else False

    def cast_condition(self, card: str, face: int) -> str | None:
        """The face's restriction, including the turn point and any further condition."""
        return cast(str | None, self.faces[card][face].get("cast_condition"))

    def paragraphs(self, card: str) -> list[str]:
        """The paragraphs of the Oracle text of every face of `card`, each without the station
        symbol that may begin it ([`STATION_SYMBOL`])."""
        return [
            STATION_SYMBOL.sub("", p)
            for face in self.faces.get(card, [])
            for p in self.oracle.get(cast(str, face["name"]), "").split("\n")
        ]

    def forbids_spending_mana(self, card: str, face: int) -> bool:
        return any(a.get("forbids_spending_mana") for a in self.abilities(card, face))

    def split_second(self, card: str) -> bool:
        """Whether a face of `card` has split second: while it is on the stack, players may
        only activate mana abilities and take special actions."""
        faces = range(max(1, len(self.faces.get(card, []))))
        return any(
            a.get("split_second") for f in faces for a in self.abilities(card, f)
        )

    def delve_reachable(
        self, setup: Json, seat: object, taps: list[str] | None
    ) -> None:
        """Raises `Unsupported` unless XMage's AI would delve as Vellum did. It pays with mana
        sources first and delves only for what they cannot pay, so a delve is replayable only
        when every untapped mana source of the caster `seat` on the setup's battlefield is
        among the `taps` of the cast."""
        battlefield = cast(
            list[Json],
            cast(list[Json], setup["players"])[cast(int, seat)]["battlefield"],
        )
        sources = [
            b
            for b in battlefield
            if not b["tapped"] and self.mana_text(cast(str, b["card"])) is not None
        ]
        if len(sources) > len(taps or []):
            raise Unsupported(
                "a delve with mana sources left untapped, which XMage's AI taps first"
            )

    def mana_text(self, source: str) -> str | None:
        """The text of a mana source's one mana ability, `{T}: Add` and what it makes, where
        that is all it can tap for. XMage taps its own choice of sources for a payment, so a
        payment tapping only these is replayed."""
        if source in self.modal_back:
            return None
        mana = [a for a in self.abilities(source) if a["kind"] == "Mana"]
        return tap_text(mana[0]) if len(mana) == 1 else None

    def taps_for_one_mana(self, source: str) -> bool:
        """Whether every mana ability of `source` costs only a tap and makes one mana."""
        if source in self.modal_back:
            return False
        mana = [a for a in self.abilities(source) if a["kind"] == "Mana"]
        return bool(mana) and all(
            a.get("cost") == {"parts": [{"action": "Tap", "of": "This"}]}
            and cast(Json, a["produces"])["amount"] == 1
            for a in mana
        )

    def mana_choice(self, source: str) -> bool:
        """Whether XMage must choose among mana abilities or faces when tapping `source`."""
        mana = [a for a in self.abilities(source) if a["kind"] == "Mana"]
        return len(mana) > 1 or (bool(mana) and source in self.modal_back)

    def _has_ability_fact(self, fact: str) -> bool:
        return any(a.get(fact) for name in self.faces for a in self.abilities(name))

    def replaced_mana_source_text(self, source: str) -> str | None:
        """Find the printed tap ability when the trace describes its replaced product."""
        abilities = [
            (i, a) for i, a in enumerate(self.abilities(source)) if a["kind"] == "Mana"
        ]
        if len(abilities) != 1 or not self._has_ability_fact("replaces_land_mana"):
            return None
        index, ability = abilities[0]
        product = cast(Json, ability["produces"])
        return (
            self.tap_mana_text(source, "Own", index) if product["amount"] != 1 else None
        )

    def other_mana_text(self, source: str, made: Json) -> str | None:
        """XMage's text for the ability that made `made` where `made_text` names none."""
        replaced = self.replaced_mana_source_text(source)
        abilities = self.abilities(source)
        return (
            replaced
            or sacrifice_tap_text(abilities, made)
            or restricted_life_text(abilities, made)
            or granted_life_text(abilities, made)
        )

    def change_land_types(self) -> bool:
        """Whether a card changes land types, so a land may tap for mana its text does not
        name and a payment's mana ability cannot be named from its text."""
        return self._has_ability_fact("changes_land_types")

    def sacrificed_for_mana_of_any_color(self, source: str) -> bool:
        """Whether `source` sacrifices itself for a color the trace does not record."""
        for a in self.abilities(source):
            if a["kind"] != "Mana":
                continue
            parts = cast(list[Json], cast(Json, a.get("cost", {})).get("parts", []))
            colors = cast(list[str], cast(Json, a["produces"])["colors"])
            sacrifice = {"action": "Sacrifice", "of": "This"} in parts
            if sacrifice and len(colors) > 1:
                return True
        return False

    def counter_mana(self, source: str) -> bool:
        """Whether a mana ability of `source` costs removing a counter from it, which XMage is
        told to activate by its text, with the color the trace records."""
        return any(
            a["kind"] == "Mana"
            and (
                removes_counter(cast(Json, a.get("cost", {})))
                or any(
                    part.get("counted")
                    for part in cast(
                        list[Json], cast(Json, a.get("cost", {})).get("parts", [])
                    )
                )
            )
            for a in self.abilities(source)
        )

    def restricted_mana(self, source: str) -> bool:
        """Whether `source` makes restricted mana, whose ability and color the oracles ask
        for and the trace records, as with Cavern of Souls' colored mana."""
        return any(
            a["kind"] == "Mana" and a.get("restricted") for a in self.abilities(source)
        )

    def made_text(
        self, source: str, made: Json, *, grants_first: bool = False
    ) -> str | None:
        """Start of the `{T}`-only ability text that made `made`, including grants in the
        scenario. It matches the restriction and makes one color or one mana of any color.
        """
        color = cast(str, made["color"])
        made_amount = cast(int, made.get("amount", 1))
        granted = [g for _, gs in self.grants for g in gs]
        abilities = self.abilities(source)
        for a in granted + abilities if grants_first else abilities + granted:
            if a["kind"] != "Mana" or bool(a.get("restricted")) != made["restricted"]:
                continue
            if a.get("cost") != {"parts": [{"action": "Tap", "of": "This"}]}:
                continue
            produces = cast(Json, a["produces"])
            colors = cast(list[str], produces["colors"])
            amount = cast(int, produces["amount"])
            if amount != made_amount:
                continue
            if colors == [color]:
                return "{T}: Add " + SYMBOLS[color] * amount
            if color in colors and amount == 1:
                if len(colors) == len(SYMBOLS) - 1:
                    return "{T}: Add one mana of any color"
                if split_color_tap(self.paragraphs(source), colors):
                    return "{T}: Add " + SYMBOLS[color]
        return granted_life_text(granted, made)

    def printed_name(self, card: str) -> str:
        """The name used to load a card, including both halves of a split card."""
        if self.shapes.get(card) in ("Split", "Room"):
            return " // ".join(cast(str, face["name"]) for face in self.faces[card][:2])
        return card

    def cast_face(self, card: str, face: int) -> str:
        """The name of the chosen spell face, or the source card of a face-down cast."""
        faces = self.faces.get(card, [])
        if face in (FACE_DOWN, FACE_DOWN_WARD) or (face == 0 and not faces):
            return card
        if 0 <= face < len(faces) and not faces[face].get("transformed"):
            return cast(str, faces[face]["name"])
        raise Unsupported(f"no castable face {face} of {card}")

    def casting(self, card: str, face: int = 0) -> list[Json]:
        """The chosen face's casting options, in the order of Vellum's `costs` bits."""
        return casting_options(self.faces.get(card, []), face)

    def first_cost(self, card: str, face: int = 0) -> str | None:
        """What the first alternative of the face's additional cost does, where that cost is a
        choice of costs: "PutCounters" blights ("blight 2 or pay {1}") and "Sacrifice"
        sacrifices ("sacrifice a creature or pay {2}"). Vellum takes it without asking where
        the other can't be paid, where XMage's `OrCost` still asks.
        """
        faces = self.faces.get(card, [])
        if not 0 <= face < len(faces):
            return None
        for part in cast(list[Json], faces[face].get("additional_cost", [])):
            if part.get("action") != "OneOf":
                continue
            alternatives = cast(list[Json], part.get("one_of", []))
            first = (
                cast(list[Json], alternatives[0].get("parts", []))
                if alternatives
                else []
            )
            return cast("str | None", first[0].get("action")) if first else None
        return None

    def casting_bit(self, card: str, keyword: str, face: int = 0) -> int | None:
        return casting_bit(self.casting(card, face), keyword)

    def targets_in_cast(self, card: str, face: int | None = None) -> bool:
        """Whether a spell's targets go in the cast command rather than the target queue:
        TestPlayer's addTarget does not handle targets that mix spells with permanents
        or stack abilities.
        """
        return any(
            t["kind"] in ("SpellOrPermanent", "SpellOrTriggeredAbility")
            for a in self.abilities(card, face)
            if a["kind"] == "Spell"
            for t in cast(list[Json], a.get("targets", []))
        )

    def targets_abilities(self, card: str, face: int | None = None) -> bool:
        """Whether a spell targets an activated or triggered ability on the stack, which
        XMage names by its name's prefix, "stack ability (", in the cast command."""
        return any(
            cast(str, t["kind"]).endswith("Ability")
            for a in self.abilities(card, face)
            if a["kind"] == "Spell"
            for t in cast(list[Json], a.get("targets", []))
        )

    def unless(self, card: str, action: str) -> bool:
        """Whether an ability's effect happens unless a player pays with `action`: "Sacrifice" or
        "Tap" a permanent."""
        return any(
            instruction["kind"] == "Unless"
            and any(
                part["action"] == action
                for part in cast(
                    list[Json], cast(Json, instruction.get("cost", {})).get("parts", [])
                )
            )
            for ability in self.abilities(card)
            for instruction in cast(list[Json], ability.get("instructions", []))
        )

    def discards_to_prevent_life_loss(self, card: str) -> bool:
        """Whether an ability lets a player discard a card to avoid losing life."""
        return any(
            instruction["kind"] == "Unless"
            and effect["kind"] == "LoseLife"
            and any(
                part["action"] == "Discard"
                for part in cast(
                    list[Json], cast(Json, instruction.get("cost", {})).get("parts", [])
                )
            )
            for ability in self.abilities(card)
            for instruction, effect in pairwise(
                cast(list[Json], ability.get("instructions", []))
            )
        )

    def has_ward(self, card: str) -> bool:
        """Whether the card has ward or Frost Titan's ward-like trigger, which asks the
        targeting player to pay; XMage asks even one who cannot (CR 118.3)."""
        return any(
            instruction["kind"] == "Ward" or counters_unless_mana(ability, instruction)
            for ability in self.abilities(card)
            for instruction in cast(list[Json], ability.get("instructions", []))
        )

    def unless_pays(self, card: str, face: int | None = None) -> bool:
        """Whether resolving `card` asks a target's controller to pay a mana cost or have it
        countered. XMage asks even a controller who cannot pay, where Vellum asks nothing
        (CR 118.3): its mana costs can always be paid as far as its question is concerned.
        """
        return any(
            instruction["kind"] == "Unless"
            and "mana" in cast(Json, instruction.get("cost", {}))
            for ability in self.abilities(card, face)
            if ability["kind"] == "Spell"
            and any(
                target["kind"] in _SPELL_TARGET_KINDS
                for target in cast(list[Json], ability.get("targets", []))
            )
            for instruction in cast(list[Json], ability.get("instructions", []))
        )

    def enters_stunned(self, card: str) -> bool:
        """Whether `card` enters tapped with stun counters, which XMage's setup gives it."""
        text = self.oracle.get(card, "")
        return re.search(r"enters tapped with [^.]*stun counter", text) is not None

    def untaps_up_to(self, card: str) -> bool:
        """Whether resolving `card` untaps up to some number of permanents, which XMage first
        offers to do for all its controller's tapped lands ("Include your tapped lands to
        untap?") when there are no more of them than it untaps."""
        return self.instruction(card, "UntapUpTo") is not None

    def may_choose(self, card: str) -> tuple[bool, str] | None:
        """For a resolving ability where Vellum asks whether to choose a card and then which:
        whether XMage asks the yes or no too, and the queue it takes the card from. An
        optional choice among cards XMage asks once, for up to one card; a look or reveal of
        the top of a library with an optional pick it asks as a yes or no, then a target.
        An optional imprint or a move from hand to the battlefield asks yes or no, then
        uses the choice queue for the hand card.
        """
        if any(i.get("optional") for i in self.hand_exile_choices(card)):
            return (True, "setChoice")
        if self.puts_chosen_hand_card_onto_battlefield(card):
            return (True, "setChoice")
        if self.looks_twice(card):
            return (False, "setChoice")
        for i in self.instructions(card):
            if i["kind"] == "Choose" and i.get("optional"):
                return (False, "setChoice")
            if i["kind"] == "Dig" and i.get("take") in ("MayReveal", "MayTakeRevealed"):
                return (True, "addTarget")
            take = i.get("take") if i["kind"] == "Dig" else None
            if isinstance(take, dict) and take.get("looked"):
                return (False, "setChoice")
            if isinstance(take, dict) and "else" in take:
                return (True, "addTarget")
            if isinstance(take, dict) and take.get("up_to") and take.get("count") == 1:
                return (True, "addTarget")
        return None

    def looks_twice(self, card: str) -> bool:
        """Whether resolving `card` looks at cards and picks among them twice
        (`Taken::ChooseThen`): one for one place, "then" others for another."""
        return any(
            i["kind"] == "Dig"
            and isinstance(i.get("take"), dict)
            and "then" in cast(Json, i["take"])
            for i in self.instructions(card)
        )

    def puts_chosen_hand_card_onto_battlefield(self, card: str) -> bool:
        """Whether a resolving ability gives the player an optional move from hand to play."""
        for ability in self.abilities(card):
            instructions = cast(list[Json], ability.get("instructions", []))
            for choose, move in pairwise(instructions):
                if (
                    choose["kind"] == "Choose"
                    and choose.get("optional")
                    and choose.get("objects") == "InZoneOf Hand"
                    and move["kind"] == "PutOntoBattlefield"
                    and move.get("objects") == "Those"
                ):
                    return True
        return False

    def hidden_pick(self, card: str | None) -> bool:
        """Whether resolving `card` has each player pick a card of their hand without revealing
        it (CR 101.4a), which Vellum asks of every player as one pick of a card or none, and XMage
        as a yes or no ("put a card onto the battlefield?") and then the card, as a target.
        """
        if card is None:
            return False
        return any(
            i["kind"] == "Choose" and i.get("hidden") for i in self.instructions(card)
        )

    def enters_as_copy(self, card: str) -> bool:
        """Whether `card` may enter as a copy of a permanent its controller chooses, which
        Vellum asks as one pick of the permanent or none, and XMage as a yes or no ("use the
        copy effect?") and then the permanent."""
        return any(a.get("enters_as_copy") for a in self.abilities(card))

    def may_search(self, card: str) -> bool:
        """Whether resolving `card` may search a library: a yes or no and then the search,
        which XMage asks as a target from the library even with no card to find, where Vellum,
        with nothing to choose, asks nothing."""
        search = self.instruction(card, "Search")
        return search is not None and bool(search.get("may"))

    def search_by_each_player(self, card: str) -> bool:
        """Whether resolving `card` has each player who lost objects to it search their library
        for that many cards: XMage asks a search of each of them even with nothing to find,
        where Vellum asks nothing."""
        search = self.instruction(card, "Search")
        return (
            search is not None
            and search.get("player") == "EachPlayer"
            and not isinstance(search.get("count"), int)
        )

    def choices_as_targets(self, card: str) -> bool:
        """Whether XMage takes the choices resolving `card` from the target queue.

        A mandatory choice of a card to exile from hand uses the target queue, as does a
        search of only the player's own library. A card found in "your library and/or
        graveyard" is a choice.
        """
        return any(
            i["kind"] in CHOICES_AS_TARGETS
            or i["kind"] == "SearchZones"
            and "search your library for" in self.oracle.get(card, "").lower()
            for i in self.instructions(card)
        ) or any(not i.get("optional") for i in self.hand_exile_choices(card))

    def keep_by_type_as_targets(self, source: str) -> bool:
        """XMage's multi-category keep for all players uses chooseTarget.

        One-category effects and effects that only ask opponents use choose.
        """
        return any(
            instruction["kind"] == "KeepByTypeSacrificeRest"
            and instruction.get("player") == "EachPlayer"
            and cast(int, instruction.get("keep_categories", 0)) > 1
            for instruction in self.instructions(source)
        )

    def chooses_exiled_card_with_counter(self, card: str) -> bool:
        """Whether an ability chooses a card whose exile counter makes it eligible."""
        return any(
            i["kind"] == "Choose" and i.get("exile_counter")
            for i in self.instructions(card)
        )

    def hand_exile_choices(self, card: str) -> Iterable[Json]:
        """The choices of cards from hand that the same ability exiles and links."""
        for ability in self.abilities(card):
            instructions = cast(list[Json], ability.get("instructions", []))
            for choose, exile in pairwise(instructions):
                if (
                    choose["kind"] == "Choose"
                    and choose.get("objects") == "InZoneOf Hand"
                    and exile["kind"] == "ExileLinked"
                    and exile.get("objects") == "Those"
                ):
                    yield choose

    def refuse_unplaceable_setup(self, setup: Json) -> None:
        """The oracle setup formats cannot flip cards, reveal companions or link exiled cards."""
        for player in cast(list[Json], setup["players"]):
            if player.get("companion"):
                raise Unsupported("a companion revealed before the game")
            for permanent in cast(list[Json], player["battlefield"]):
                if permanent.get("exiled_with"):
                    raise Unsupported("cards exiled with a permanent in setup")
                card = cast(str, permanent["card"])
                if self.shapes.get(card) == "Flip" and setup_face(permanent):
                    raise Unsupported("a flip card that starts flipped")

    def refuse_identical_damage_replacements(self, setup: Json) -> None:
        """Refuses a scenario that starts with two permanents of one card whose replacement
        effect modifies damage, as two Furnaces of Rath: XMage asks the player dealt the damage
        to order the two (`chooseReplacementEffect`), where Vellum applies effects that do the
        same together, asking nothing (CR 616.1e lets the player choose any)."""
        names = [
            cast(str, p["card"])
            for player in cast(list[Json], setup["players"])
            for p in cast(list[Json], player["battlefield"])
        ]
        for name in sorted(set(names)):
            text = self.oracle.get(name, "")
            if (
                names.count(name) > 1
                and "would deal damage" in text
                and "instead" in text
            ):
                raise Unsupported(f"ordering the replacement effects of two {name}")

    def chooses_as_it_enters(self, card: str, *choices: str) -> bool:
        """Whether `card` makes a given choice as it enters (CR 614.12a). XMage asks during
        setup, while Vellum makes no choice; the exporter skips XMage's color and type prompts.
        """
        text = self.oracle.get(card, "")
        # Sorcerous Spyglass looks at a hand first and then chooses "any" name.
        return any(
            re.search(
                rf"enters, (?:look at [^.]*, then )?choose (?:a|any) {choice}", text
            )
            for choice in choices
        )

    def skipped_enter_choice(self, card: str) -> str | None:
        """XMage setup choice for a color or type prompt, or None."""
        text = self.oracle.get(card, "")
        if self.chooses_as_it_enters(card, "creature type") and "enters with" in text:
            return "Brushwagg"
        if self.chooses_as_it_enters(
            card,
            "color",
            "creature type",
            "planeswalker type",
            "basic land type",
            "card type",
        ):
            # XMage finds no payable mana at all beside a land that taps for "the chosen
            # color" and has none, so such a land gets one.
            if "of the chosen color" in text and "other than" not in text:
                return "White"
            return "[choice_skip]"
        return None

    def mode_chosen_as_it_enters(self, card: str) -> str | None:
        """The first of the two modes `card` chooses between as it enters, such as Barrensteppe
        Siege's "choose Abzan or Mardu" (CR 614.12a), or None if it has no such choice.
        """
        found = re.search(
            r"enters, choose ([A-Z]\w*) or [A-Z]\w*\.", self.oracle.get(card, "")
        )
        return found[1] if found else None

    def is_formless_without_choice(self, card: str) -> bool:
        """Whether `card` gets its power and toughness only from a form chosen as it enters,
        as Corrupted Shapeshifter and Primal Clay do."""
        return (
            re.search(
                r"enters(?: or is turned face up)?, it becomes your choice of",
                self.oracle.get(card, ""),
            )
            is not None
        )

    def scries(self, card: str) -> bool:
        """Whether `card` scries. Vellum chooses bottom cards one at a time, then the rest top
        down; XMage takes the bottom cards as one target list."""
        return self.instruction(card, "Scry") is not None

    def puts_any_on_bottom(self, card: str) -> bool:
        """Whether resolving `card` puts any number of hand cards on the library bottom. Vellum
        asks for the cards one at a time, ending with a pick of none unless the hand runs
        out; XMage asks once for a list of them as a target."""
        return self.instruction(card, "PutAnyOnBottom") is not None

    def takes(self, card: str, face: int | None = None) -> int | None:
        """How many cards resolving `card` puts into a hand from a look at the top of a
        library, the rest going to the bottom in any order, or manifests or cloaks. Vellum
        chooses those one at a time, then the rest for the bottom one at a time, each under
        the one before; XMage takes the first as one target list and the bottom order, in the
        same sense, from the choice queue."""
        dig = self.instruction(card, "Dig", face)
        return None if dig is None or dig.get("top") else cards_taken(dig)


# The doors of a Room that each face of its definition has unlocked, the left one first
# (`vellum_card`'s `Shape::Room`).
UNLOCKED_DOORS: dict[int, tuple[bool, bool]] = {
    0: (True, False),
    1: (False, True),
    2: (True, True),
    3: (False, False),
}


def setup_face(spec: Json) -> int:
    """The face of a permanent the oracle harness puts on the battlefield."""
    index = cast(int, spec["face"])
    if index in (FACE_DOWN, FACE_DOWN_WARD):
        raise Unsupported(f"setting up {spec['card']} face down")
    return index
