"""Export a Vellum scenario's opening position as Forge GameState text."""

from __future__ import annotations

from collections.abc import Iterable, Iterator, Mapping
from dataclasses import dataclass
from itertools import count
from pathlib import Path
from typing import cast

from . import card_store
from .card_facts import Cards, UNLOCKED_DOORS, Unsupported
from .forge_ante import listed
from .forge_casting import melded, placed_face
from .forge_commander import CommanderMark
from .forge_positions import PHASES
from .oracle_counters import forge_counters, require_counter
from .oracle_tokens import token_script

JsonObject = dict[str, object]

# Vellum's CounterKind variants as Forge's counter names.
COUNTERS: Mapping[str, str] = forge_counters()


@dataclass(frozen=True)
class Card:
    loyalty: int | None
    oracle: str
    land: bool
    defense: int | None = None
    mana_cost: str = ""
    dungeon: bool = False


def card_faces(store: Path, names: Iterable[str]) -> dict[str, Card]:
    """Every face name of the cards in `names` and of their tokens in the card store with what a
    GameState line needs, its printed loyalty, which GameState does not supply on its own, and
    its Oracle text and mana cost, from which Forge builds its description of an ability.
    """
    faces: dict[str, Card] = {}
    found, tokens = card_store.named(store, names)
    for record in [*found, *tokens]:
        for face in cast(list[JsonObject], record["faces"]):
            loyalty = face.get("loyalty")
            defense = face.get("defense")
            types = str(face.get("type_line", "")).split("—", 1)[0].split()
            # A loyalty of X is that of the spell, so a permanent placed without
            # counters has none.
            faces[cast(str, face["name"])] = Card(
                int(cast(str, loyalty)) if loyalty not in (None, "X") else None,
                cast(str, face.get("oracle_text", "")),
                "Land" in types,
                int(cast(str, defense)) if defense is not None else None,
                cast(str, face.get("mana_cost", "")),
                "Dungeon" in types,
            )
    return faces


def face_name(card: str, face: int, faces: Mapping[str, Card], store: Path) -> str:
    """The name of face `face` of the card named `card`."""
    if face == 0:
        return card
    with card_store.Store(store) as cards_store:
        record = cards_store.card(card)
    if record is not None:
        names = [cast(str, f["name"]) for f in cast(list[JsonObject], record["faces"])]
        if names[0] == card and face < len(names):
            return names[face]
    raise Unsupported(f"no face {face} of {card}")


def state_text(
    setup: JsonObject, faces: Mapping[str, Card], store: Path, cards: Cards
) -> str:
    """The scenario's setup as a GameState text: one `key=value` line each."""
    cards.refuse_unplaceable_setup(setup)
    players = cast(list[JsonObject], setup["players"])
    lines = [
        f"turn={setup['turn']}",
        f"activeplayer=p{setup['active']}",
        f"activephase={PHASES[cast(str, setup['step'])]}",
        # Every permanent has been under its controller's control since their turn began.
        "removesummoningsickness=true",
    ]
    for seat, (player, (links, exiled)) in enumerate(
        zip(players, linked_exile(players), strict=True)
    ):
        lines.append(f"p{seat}life={player['life']}")
        if player.get("speed"):
            # GameState gives a player with speed the speed's inherent ability as it loads.
            lines.append(f"p{seat}speed={player['speed']}")
        counters = []
        for entry in cast(list[JsonObject], player.get("counters", [])):
            kind = COUNTERS.get(cast(str, entry["kind"]))
            if kind is None:
                raise Unsupported(f"starting {entry['kind']} counters on a player")
            if kind != "RAD":  # The harness gives these after loading (`rad_setup`).
                counters.append(f"{kind}={entry['count']}")
        if counters:
            lines.append(f"p{seat}counters={','.join(counters)}")
        marker = CommanderMark(cast(list[str], player.get("commanders", [])))
        command = cast(list[str], player.get("command", []))
        if command:
            # A commander that starts in the command zone is one Forge's GameState marks.
            printed = ";".join(marker.mark(cards.printed_name(n), n) for n in command)
            lines.append(f"p{seat}command={printed}")
        for zone in ("hand", "graveyard", "exile", "library"):
            # GameState lists every zone top first, as the dump does.
            printed = [
                marker.mark(cards.printed_name(name), name)
                for name in listed(player, zone)
            ]
            if zone == "exile":
                printed[:0] = [
                    marker.mark(cards.printed_name(name) + flags, name)
                    for name, flags in exiled
                ]
            if zone == "graveyard":
                # Forge keeps a graveyard bottom first and loads it in the order listed. What
                # reads its top card, as Bösium Strip does, takes the last one.
                printed.reverse()
            lines.append(f"p{seat}{zone}={';'.join(printed)}")
        # Forge's venture effect creates dungeons from its token library.
        sideboard = [
            name
            for name in cast(list[str], player.get("sideboard", []))
            if name not in faces or not faces[name].dungeon
        ]
        if sideboard:
            printed = ";".join(cards.printed_name(name) for name in sideboard)
            lines.append(f"p{seat}sideboard={printed}")
        permanents = []
        for index, permanent in enumerate(
            cast(list[JsonObject], player["battlefield"])
        ):
            text = (
                room_text(permanent)
                if cards.shapes.get(cast(str, permanent["card"])) == "Room"
                else permanent_text(permanent, faces, store, cards.faces)
            )
            text += melded(cards, cast(str, permanent["card"]))
            permanents.append(
                marker.mark(text + links.get(index, ""), cast(str, permanent["card"]))
            )
        lines.append(f"p{seat}battlefield={';'.join(permanents)}")
    return "\n".join(lines)


def room_text(permanent: JsonObject) -> str:
    """A Room's GameState entry, which names each door that it has unlocked."""
    parts = [cast(str, permanent["card"]), "NoETBTrigs"]
    if permanent["tapped"]:
        parts.append("Tapped")
    if permanent["counters"] is not None:
        raise Unsupported(f"{permanent['card']} starting with counters")
    for unlocked, state in zip(
        UNLOCKED_DOORS[placed_face(permanent)], ("LeftSplit", "RightSplit")
    ):
        if unlocked:
            parts.append(f"UnlockedRoom:{state}")
    return "|".join(parts)


def permanent_text(
    permanent: JsonObject,
    faces: Mapping[str, Card],
    store: Path,
    named: Iterable[str] = (),
) -> str:
    card = cast(str, permanent["card"])
    if permanent.get("token") and (script := token_script(store, card, named)):
        index, placed = 0, f"T:{script}"
    else:
        index, placed = placed_face(permanent), card
    # These permanents start on the battlefield. Forge's NoETBTrigs setup path
    # places them there without an origin zone, bypassing entry replacements.
    parts = [placed, "NoETBTrigs"]
    if permanent["tapped"]:
        parts.append("Tapped")
    if index:
        parts.append("Transformed")
    counters = cast(JsonObject | None, permanent["counters"])
    up = faces.get(face_name(card, index, faces, store))
    if counters is not None:
        kind = require_counter(
            COUNTERS, cast(str, counters["kind"]), "Forge", "on a permanent"
        )
        parts.append(f"Counters:{kind}={counters['count']}")
    elif up is not None and up.loyalty is not None:
        # GameState sets a permanent's counters to the listed ones, none if there are none:
        # a planeswalker needs its printed loyalty spelled out.
        parts.append(f"Counters:LOYALTY={up.loyalty}")
    elif up is not None and up.defense is not None:
        # Likewise a battle needs its printed defense (CR 310.4b).
        parts.append(f"Counters:DEFENSE={up.defense}")
    return "|".join(parts)


def linked_exile(
    players: Iterable[JsonObject],
) -> Iterator[tuple[dict[int, str], list[tuple[str, str]]]]:
    """Each seat's battlefield modifiers by position and linked exile entries by name."""
    ids = count(1)
    for player in players:
        sources: dict[int, str] = {}
        exiled: list[tuple[str, str]] = []
        for index, permanent in enumerate(
            cast(list[JsonObject], player["battlefield"])
        ):
            linked = cast(list[str], permanent.get("exiled_with", []))
            if not linked:
                continue
            source = next(ids)
            cards = [next(ids) for _ in linked]
            # GameState supports its direct exile backlink, imprint list, and remembered list.
            imprinted = ",".join(map(str, cards))
            sources[index] = (
                f"|Id:{source}|Imprinting:{imprinted}|RememberedCards:{imprinted}"
            )
            exiled.extend(
                (name, f"|Id:{card}|ExiledWith:{source}")
                for name, card in zip(linked, cards, strict=True)
            )
        yield sources, exiled


def team_setup(setup: JsonObject) -> list[int] | None:
    """Each seat's team, or None without teams. Forge knows who is on whose team, and none of
    the options below, so a setup with one of them is unsupported."""
    if (teams := cast("JsonObject | None", setup.get("teams"))) is None:
        return None
    seats = len(cast(list[JsonObject], setup["players"]))
    refused = {
        "shared turns": teams["shared_turns"],
        "a shared life total": teams["shared_totals"],
        "a team leader": any(cast(list[bool], teams["leaders"])[:seats]),
        "deploying creatures": teams["deploy_creatures"],
    }
    if options := [name for name, set_ in refused.items() if set_]:
        raise Unsupported(f"Forge's teams have no {', '.join(options)}")
    return cast(list[int], teams["of_seat"])[:seats]
