"""What the XMage exporter (`xmage.py`) reads of each card's faces in the card store."""

from __future__ import annotations

from collections.abc import Iterable
from dataclasses import dataclass, field
from pathlib import Path
from typing import cast

from .card_facts import Json, token_combat_facts
from .card_store import named


@dataclass(frozen=True)
class Faces:
    """What the exporter needs of a dump's cards in the store: backs, land backs, loyalty,
    defense, toughness, mana cost, Saga faces, snow faces, subtypes and each face's Oracle text.
    """

    back: dict[str, str]
    land_back: dict[str, str]
    loyalty: dict[str, int]
    mana_cost: dict[str, str]
    oracle: dict[str, str]
    toughness: dict[str, int] = field(default_factory=dict)
    sagas: set[str] = field(default_factory=set)
    defense: dict[str, int] = field(default_factory=dict)
    snow: set[str] = field(default_factory=set)
    subtypes: dict[str, list[str]] = field(default_factory=dict)

    @staticmethod
    def load(store: Path, names: Iterable[str]) -> Faces:
        """The faces of the cards in `names`, usually `scenario_names.named_cards`' of a dump, and
        of the tokens they make."""
        back: dict[str, str] = {}
        land_back: dict[str, str] = {}
        loyalty: dict[str, int] = {}
        mana_cost: dict[str, str] = {}
        oracle: dict[str, str] = {}
        toughness: dict[str, int] = {}
        sagas: set[str] = set()
        defense: dict[str, int] = {}
        snow: set[str] = set()
        by_subtype: dict[str, list[str]] = {}
        cards, tokens = named(store, names)
        for card in cards:
            faces = cast(list[Json], card["faces"])
            names = [cast(str, f["name"]) for f in faces]
            mana_cost[names[0]] = cast(str, faces[0].get("mana_cost", ""))
            for face, name in zip(faces, names):
                oracle[name] = cast(str, face.get("oracle_text", ""))
                # Each half of a split card has its own cost, which names the half's
                # flashback ability in XMage ("Flashback {1}{R}").
                if "mana_cost" in face:
                    mana_cost.setdefault(name, cast(str, face["mana_cost"]))
                types, _, after = cast(str, face["type_line"]).partition(" — ")
                if "Snow" in types.split():
                    snow.add(name)
                subtypes = by_subtype[name] = after.split()
                if "Saga" in subtypes:
                    sagas.add(name)
                # A loyalty of X is that of the spell, so a permanent placed without
                # counters has none.
                if face.get("loyalty", "X") != "X":
                    loyalty[name] = int(cast(str, face["loyalty"]))
                if "defense" in face:
                    defense[name] = int(cast(str, face["defense"]))
                printed = cast(str, face.get("toughness", ""))
                if printed.isdigit():
                    toughness[name] = int(printed)
            if len(faces) > 1:
                back[names[0]] = names[1]
                front_land = "Land" in cast(str, faces[0]["type_line"])
                if "Land" in cast(str, faces[1]["type_line"]) and not front_land:
                    land_back[names[0]] = names[1]
        for name, (text, printed) in token_combat_facts(tokens).items():
            if name not in oracle:
                oracle[name] = text
                if printed.isdigit():
                    toughness[name] = int(printed)
        return Faces(
            back,
            land_back,
            loyalty,
            mana_cost,
            oracle,
            toughness,
            sagas,
            defense,
            snow,
            by_subtype,
        )
