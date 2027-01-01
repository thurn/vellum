"""The card and face descriptions carried by a scenario dump."""

from __future__ import annotations

from collections.abc import Sequence
from typing import cast

from .casting_facts import (
    FACE_DOWN,
    FACE_DOWN_WARD,
    casting_bit,
    casting_options,
    given_options,
)
from .lent_facts import lender
from .mana_symbols import STATION_SYMBOL
from .oracle_errors import Unsupported

Json = dict[str, object]


class ScenarioCardData:
    """Card descriptions and the lookup of faces, abilities, and casting options."""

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
        self.snow: set[str] = set()  # The snow faces, set by the XMage exporter.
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
        (CR 702.140e), and `{"Lent": [row, k]}` is the `lender`'s. A creature that exchanged its
        text box has the other's abilities as one card under it does (CR 612.5), and the card
        they are printed on is found as a lender is. Any other is as given.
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
        if not self.piles:
            # Without a mutate cast, the ability is of the text the creature took from another.
            others = [n for n in self.shapes if self.card_of(n) != self.card_of(card)]
            written = lender(card, others, self.abilities, self.grants)
            if place == 0 and written[1:] == ("Own", i):
                return written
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

    def granted_abilities(self, name: str, face: int | None = None) -> list[Json]:
        """The abilities that the static abilities of `name` grant."""
        faces = self.faces.get(name, [])
        selected = faces if face is None else faces[face : face + 1]
        return [g for f in selected for g in cast(list[Json], f.get("grants", []))]

    def grants_paid_action(self, name: str) -> bool:
        """Whether `name` lets its controller pay for an effect any number of times while the
        permission lasts, as Guardian Angel does."""
        return any(ability.get("paid_action") for ability in self.abilities(name))

    def combination_colors(self, name: str) -> list[int]:
        """The colors `name`'s "mana in any combination of" offers, where not all five."""
        found = (
            self.instruction(name, "AddManaInAnyCombination")
            or self.instruction(name, "AddManaKeptInColors")
            or {}
        )
        return cast("list[int]", found.get("colors", []))

    def instructions(
        self, name: str, face: int | None = None, *, ability_kind: str | None = None
    ) -> list[Json]:
        return [
            i
            for a in self.abilities(name, face)
            if ability_kind is None or a["kind"] == ability_kind
            for i in cast(list[Json], a.get("instructions", []))
        ]

    def instruction(self, name: str, kind: str, face: int | None = None) -> Json | None:
        """The first instruction of `kind` among what `name`'s abilities do."""
        return next(
            (i for i in self.instructions(name, face) if i["kind"] == kind), None
        )

    def divided_total(self, name: str, face: int | None = None) -> int | None:
        for i in self.instructions(name, face, ability_kind="Spell"):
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

    def written_on(self, card: str, how: str) -> str:
        """The card whose Oracle text has the ability a scenario activates of `card` as
        `{how: index}`: `card` itself for its own, or the one card that grants abilities for a
        granted one, as Thespian's Stage's copy of an Island has the Stage's ability."""
        if how == "Granted" and len(self.grants) == 1:
            return self.grants[0][0]
        return card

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
        # A back face with More Than Meets the Eye is cast converted (CR 702.162a).
        if 0 <= face < len(faces) and (
            not faces[face].get("transformed")
            or self.casting_bit(card, "MoreThanMeetsTheEye", face) is not None
        ):
            return cast(str, faces[face]["name"])
        raise Unsupported(f"no castable face {face} of {card}")

    def casting(self, card: str, face: int = 0, costs: int = 0) -> list[Json]:
        """The chosen face's casting options, in the order of Vellum's `costs` bits. With the
        `costs` of a cast, also the options past those that a rule of the game gives the spell, up
        to the last one paid for."""
        printed = casting_options(self.faces.get(card, []), face)
        return printed + given_options(self.faces, card, face, len(printed), costs)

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

    def casting_bit(
        self, card: str, keyword: str, face: int = 0, costs: int = 0
    ) -> int | None:
        return casting_bit(self.casting(card, face, costs), keyword)
