"""`vl cards`: the card pool from Scryfall's bulk data. Reads `default_cards`, every printing
of every card (scryfall.py downloads it into the cache and reuses it for a week, or until
`--refresh`), in one pass with no per-card request, and writes data/card-store.tsv, the card
store (card_store.py specifies it): a record for every card in the pool and every token or
emblem a pool card makes (its `all_parts`). The app serves the UI the records it asks for by
name (engine/crates/vellum_view/src/card_records.rs) and downloads the images themselves on
demand (engine/crates/vellum_art/src/lib.rs). Beside the store it writes set-groups.json, the
crates card files go in by first-printing set (set_groups.py), and catalogs.json, Scryfall's
type and keyword catalogs and the pool's counter kinds (catalogs.py), and supplements.json,
the Attraction printings and sticker sheets that data/supplement-manifest.json lists
(supplements.py).

The pool includes cards Scryfall lists as legal in Commander or whose Vintage legality is
anything but not_legal. It also includes dungeon and designation cards, and leaves out each
card named in data/card-pool-exclusions.json. A run prints how many cards it kept and how many
it dropped for each reason. A sticker sheet is not a card (CR 123), so it gets no record.

Each card shows one printing. data/card-printings.csv pins some (name, set, collector_number).
Any other card shows its original art, the illustration of its first printing, in the newest
printing of that art that looks like an ordinary card of it: a reprint's scan or render is
cleaner than the early scans, and its text closer to the oracle's (Alpha's Counterspell, an
"Interrupt" dark with age, takes Dominaria Remastered's retro-frame reprint). The basic lands
are John Avon's full-art lands from Unstable. An English printing with a name of its own, such
as a Through the Omenpaths card that Arena names differently from Scryfall's oracle, takes its
printed name and text, so it is keyed by the name the engine knows. A name that no paper
card has, as Arena's are, is used only for a card with no other printing.

A deck's cards may show several printings, as the Secret Lair Dandân deck's Islands do:
data/deck-printings.csv lists them (`deck,name,set,collector_number,copies`), and each row
becomes a `printing:<set>/<collector_number>` record in the store, beside the card records. A
row that names no English printing of that card in the bulk file fails the run.

`--sample FILE NAME...` writes the printings of the decks' cards (`implemented_names`), the pinned
ones and the supplement manifest's, and every printing of each NAME, in the bulk file's shape: the tests' fixture.
"""

from __future__ import annotations

import argparse
import csv
import json
import sys
from collections import Counter, defaultdict
from collections.abc import Iterable
from dataclasses import dataclass, field
from pathlib import Path
from typing import cast

from . import (
    card_files,
    card_images,
    card_store,
    catalogs,
    dungeon_rooms,
    paths,
    scryfall,
    set_groups,
    supplements,
)
from .card_store import split_face_colors
from .deck_printings import DeckPrinting, deck_printings
from .unprinted_tokens import token_colors, type_line_correction, unprinted_by_maker

# Scryfall's card back images: /<size>/<id[0]>/<id[1]>/<card_back_id>.jpg.
DATA: Path = paths.REPO / "data"
# The basic lands, which any deck may play.
BASICS = ("Plains", "Island", "Swamp", "Mountain", "Forest")
# The basics' printings: John Avon's full-art lands from Unstable.
BASIC_PRINTINGS: dict[str, tuple[str, str]] = {
    "Plains": ("ust", "212"),
    "Island": ("ust", "213"),
    "Swamp": ("ust", "214"),
    "Mountain": ("ust", "215"),
    "Forest": ("ust", "216"),
}
# Kinds of sets whose printings are not a card's first real one: collectors' and joke sets,
# tokens, and Arena's rebalanced cards.
NOT_FIRST: frozenset[str] = frozenset(
    {"memorabilia", "funny", "token", "minigame", "alchemy", "treasure_chest"}
)
# Nor do a card's printings in promo sets show its art as an ordinary card would: they carry
# foil glare, watermarks and stamps (a judge gift, a Friday Night Magic promo); nor do the
# all-foil sets', whose scans catch the glare.
NOT_REPRINT: frozenset[str] = NOT_FIRST | {"promo", "from_the_vault", "premium_deck"}
# The List's reprints, each stamped with a planeswalker symbol.
STAMPED_SETS: frozenset[str] = frozenset({"plst", "ulst"})
# Promos stamped or marked as other than the card.
STAMPED_PROMOS: frozenset[str] = frozenset(
    {
        "prerelease",
        "datestamped",
        "stamped",
        "promopack",
        "playtest",
        "thick",
        "serialized",
    }
)
# Frame treatments that change a card's look from its ordinary frame.
TREATMENTS: frozenset[str] = frozenset(
    {"showcase", "extendedart", "etched", "inverted", "shatteredglass", "fullart"}
)
PRINTINGS: Path = DATA / "card-printings.csv"
EXCLUSIONS: Path = DATA / "card-pool-exclusions.json"
IMAGE_VERSIONS = ("art_crop", "normal", "large")
# The characteristics a store record's face keeps (CR 109.3), less name, colors and color
# indicator, which follow.
STORE_FACE_FIELDS: tuple[str, ...] = (
    "mana_cost",
    "type_line",
    "oracle_text",
    "power",
    "toughness",
    "loyalty",
    "defense",
)
NOT_LEGAL = "not legal in Commander and marked not_legal in Vintage"

# Prefer the Double Masters Copy illustration over the generic token Scryfall links.
TOKEN_PRINTINGS = {
    "2115c141-f2fb-4bfd-a8b5-2943bad9f418": "6870a2af-80e1-4813-a332-2b1bd789f1c1",
}

Json = dict[str, object]

# Designations no card makes as a token, drawn from the Scryfall token printing of the same
# name less "The": the engine's definition of the city's blessing (CR 702.131c) is named
# "The City's Blessing", and the store must answer that name. An enduring story (CR 702.195b)
# has one name in both.
DESIGNATION_TOKENS: dict[str, str] = {
    "City's Blessing": "The City's Blessing",
    "Enduring Story": "Enduring Story",
}

# A pinned printing: set code and collector number.
Printing = tuple[str, str]


def implemented_names() -> list[str]:
    """The name of every card with a file under `engine/cards`, then the basic lands, each once."""
    return list(dict.fromkeys([*card_files.implemented(), *BASICS]))


def listed(path: Path = card_store.STORE) -> tuple[list[Json], list[Json]]:
    """The store's records for `implemented_names`' cards, each once, and for the tokens and emblems
    they make: the cards the tools work on. It looks up every implemented card, which takes
    seconds, so code that knows which cards it needs calls `card_store.named`."""
    with card_store.Store(path) as store:
        found = {str(r["scryfall_id"]): r for r in store.cards(implemented_names())}
        return list(found.values()), store.all_made_by(found.values())


def printings(path: Path) -> dict[str, Printing]:
    """Pinned printings by card name, the basics' among them."""
    pins = dict(BASIC_PRINTINGS)
    if path.exists():
        with path.open(newline="") as f:
            for row in csv.DictReader(f):
                pins[row["name"]] = (row["set"], row["collector_number"])
    return pins


def exclusions(path: Path) -> dict[str, str]:
    """Cards left out despite qualifying for the pool, by name, with the reason."""
    return cast(dict[str, str], json.loads(path.read_text()))


def first_of(found: list[Json]) -> Json:
    """A card's first printing, which has its original art, of its printings oldest first: the
    earliest English one sold in paper that is no promo, oversized card or printing of the
    kinds `NOT_FIRST` names; failing that, the earliest in paper (a card printed only in joke
    sets), else the earliest at all (one printed only on Arena)."""
    paper = [
        p
        for p in found
        if not p.get("digital")
        and not p.get("promo")
        and not p.get("oversized")
        and p.get("lang", "en") == "en"
    ]
    real = [p for p in paper if p.get("set_type") not in NOT_FIRST]
    return (real or paper or found)[0]


def shows_original_art(p: Json, first: Json) -> bool:
    """Whether printing `p` shows `first`'s illustration as an ordinary card of it would: in
    English, with the same border and a frame no older (never a modern card in a retro frame,
    nor the Future Sight frame), at full size, and with no treatment, stamp or alternate
    look. It is sold in paper, or else only on Magic Online, whose renders are clean: Scryfall
    renders a digital card Arena has as Arena draws it, dropping the flavor text and changing
    the type. It has a high-resolution image."""
    illustration = first.get("illustration_id")
    games = cast(list[str], p.get("games", []))
    frame = str(p.get("frame", ""))
    return (
        illustration is not None
        and p.get("illustration_id") == illustration
        and p.get("lang") == "en"
        and p.get("border_color") == first.get("border_color")
        # The frames are named by the year they began: "1993", "1997", "2003", "2015".
        and frame != "future"
        and frame >= str(first.get("frame", ""))
        and not p.get("oversized")
        and not p.get("full_art")
        and not p.get("textless")
        and not TREATMENTS & set(cast(list[str], p.get("frame_effects", [])))
        and not STAMPED_PROMOS & set(cast(list[str], p.get("promo_types", [])))
        and p.get("set_type") not in NOT_REPRINT
        and p.get("set") not in STAMPED_SETS
        and ("paper" in games or games == ["mtgo"])
        and p.get("image_status") == "highres_scan"
    )


def released(p: Json) -> tuple[str, str, int, str]:
    """Orders printings oldest first, as Scryfall's searches by release date do."""
    number = str(p["collector_number"])
    digits = "".join(c for c in number if c.isdigit())
    return (str(p.get("released_at", "")), str(p["set"]), int(digits or 0), number)


def is_digital_rename(p: Json) -> bool:
    """Whether a printing gives the card a name of its own that no paper card has."""
    return has_own_name(p) and "paper" not in cast(list[str], p.get("games", []))


def choose(found: list[Json]) -> Json:
    """The printing a card shows, of its printings oldest first: the newest that
    `shows_original_art`, else its first (`first_of`). A printing that only Arena or Magic
    Online has, under a name of its own (`has_own_name`), is chosen only for a card with no
    other: the card goes by its regular name, which the oracles know."""
    found = [p for p in found if not is_digital_rename(p)] or found
    first = first_of(found)
    matching = [p for p in found if shows_original_art(p, first)]
    return matching[-1] if matching else first


def oracle_id(card: Json) -> str:
    """A card's oracle id; a reversible card's faces each carry their own, and the first
    names the card."""
    faces = cast(list[Json], card.get("card_faces", [{}]))
    return str(card.get("oracle_id") or faces[0].get("oracle_id"))


def is_dungeon(card: Json) -> bool:
    """Whether a record is a dungeon card (CR 309), whose first face's type line begins with
    "Dungeon". No dungeon is legal in Vintage: each is a card outside the game that a player
    puts into the command zone as they venture; Undercity's back is the initiative."""
    faces = cast(list[Json], card.get("card_faces", [card]))
    return str(faces[0].get("type_line", "")).startswith("Dungeon")


# Designation cards (CR 726) are kept like dungeons; the initiative's is Undercity's back.
DESIGNATION_CARDS: frozenset[str] = frozenset({"The Monarch"})


def drop_reason(
    card: Json, excluded: dict[str, str], listed: bool = False
) -> str | None:
    """Why a card is out of the pool, or None; dungeon and designation cards stay, and so does a
    card the supplement manifest lists (`listed`), unless it is excluded by name."""
    legalities = cast(Json, card.get("legalities", {}))
    if (
        not listed
        and legalities.get("vintage", "not_legal") == "not_legal"
        and legalities.get("commander") != "legal"
        and not is_dungeon(card)
        and card["name"] not in DESIGNATION_CARDS
    ):
        return NOT_LEGAL
    return excluded.get(str(card["name"]))


# The fields the pool, the printing rule and the records read, so a run keeps only these of
# each printing, and so does the tests' sample.
BULK_FIELDS: tuple[str, ...] = (
    "id",
    "oracle_id",
    "name",
    "lang",
    "released_at",
    "set",
    "set_type",
    "collector_number",
    "layout",
    "artist",
    "rarity",
    "digital",
    "promo",
    "promo_types",
    "oversized",
    "full_art",
    "textless",
    "frame",
    "frame_effects",
    "border_color",
    "illustration_id",
    "games",
    "attraction_lights",
    "image_status",
    "image_uris",
    "card_back_id",
    "colors",
    "color_identity",
    "color_indicator",
    "keywords",
    "legalities",
    "all_parts",
    "card_faces",
    "printed_name",
    "printed_text",
    *STORE_FACE_FIELDS,
)
FACE_KEYS: tuple[str, ...] = (
    "name",
    "oracle_id",
    "printed_name",
    "printed_text",
    "colors",
    "color_indicator",
    "image_uris",
    *STORE_FACE_FIELDS,
)
PART_FIELDS = ("id", "component", "type_line")


def pruned(card: Json) -> Json:
    out = {k: card[k] for k in BULK_FIELDS if k in card}
    if "legalities" in out:
        legalities = cast(Json, card["legalities"])
        out["legalities"] = {
            k: legalities[k] for k in ("vintage", "commander") if k in legalities
        }
    if "image_uris" in out:
        images = cast(Json, card["image_uris"])
        out["image_uris"] = {v: images[v] for v in IMAGE_VERSIONS}
    if "card_faces" in out:
        out["card_faces"] = [
            pruned_face(f) for f in cast(list[Json], card["card_faces"])
        ]
    if "all_parts" in out:
        # A token lists every card making it. Keep links to tokens and among meld cards.
        parts: list[Json] = []
        for part in cast(list[Json], card["all_parts"]):
            fields: tuple[str, ...]
            if is_meld_part(part):
                fields = (*PART_FIELDS, "name")
            elif makes(part):
                fields = PART_FIELDS
            else:
                continue
            parts.append({key: part[key] for key in fields if key in part})
        out["all_parts"] = parts
    return out


def pruned_face(face: Json) -> Json:
    out = {k: face[k] for k in FACE_KEYS if k in face}
    if "image_uris" in out:
        images = cast(Json, face["image_uris"])
        out["image_uris"] = {v: images[v] for v in IMAGE_VERSIONS}
    return out


@dataclass
class Pool:
    """The pool read from a bulk file: each card's printing, by oracle id, and every printing
    by Scryfall id (tokens are found there)."""

    shown: dict[str, Json] = field(default_factory=dict)
    # Each card's first printing (`first_of`), by oracle id.
    first: dict[str, Json] = field(default_factory=dict)
    by_id: dict[str, Json] = field(default_factory=dict)
    # The printings of data/deck-printings.csv, by set and collector number.
    deck: dict[Printing, Json] = field(default_factory=dict)
    # Cards (oracle ids) out of the pool, per reason.
    dropped: Counter[str] = field(default_factory=Counter)
    # Cards that failed the format eligibility rule, per set type.
    not_legal: Counter[str] = field(default_factory=Counter)
    # The printings of the supplement manifest's Attractions and sticker sheets.
    attractions: dict[Printing, Json] = field(default_factory=dict)
    sheets: dict[Printing, Json] = field(default_factory=dict)


def read_pool(
    printings: Iterable[Json],
    pins: dict[str, Printing],
    excluded: dict[str, str],
    deck: Iterable[DeckPrinting] = (),
    manifest: supplements.Manifest | None = None,
) -> Pool:
    manifest = manifest or {}
    # By Oracle id, the names and collector numbers of each manifest entry's printings.
    names: defaultdict[str, set[str]] = defaultdict(set)
    numbers: defaultdict[str, list[str]] = defaultdict(list)
    pool = Pool()
    wanted = {row.where for row in deck}
    groups: defaultdict[str, list[Json]] = defaultdict(list)
    out: dict[str, tuple[str, str]] = {}
    pinned = {printing: name for name, printing in pins.items()}
    chosen: dict[str, Json] = {}
    for raw in printings:
        card = pruned(raw)
        pool.by_id[str(card["id"])] = card
        where = (str(card["set"]), str(card["collector_number"]))
        if where in wanted and is_printed(card):
            pool.deck[where] = card
        oracle = oracle_id(card)
        entry = manifest.get(oracle)
        if entry is not None and card["set"] == entry.set:
            names[oracle].add(display_name(card))
            numbers[oracle].append(where[1])
        if supplements.is_sheet(card):
            if str(card["name"]) in excluded:
                pool.dropped[excluded[str(card["name"])]] += 1
            elif supplements.listed_sheet(card, entry):
                pool.sheets[where] = card
            else:
                pool.dropped[supplements.UNLISTED_SHEET] += 1
            continue
        reason = drop_reason(card, excluded, entry is not None)
        if reason is not None:
            out.setdefault(oracle, (reason, str(card.get("set_type"))))
            continue
        groups[oracle].append(card)
        if entry is not None and entry.role == "attraction" and where[0] == entry.set:
            if where in pool.attractions:
                raise LookupError(f"two Attraction printings at {where}")
            pool.attractions[where] = card
        if where in pinned:
            if oracle in chosen:
                raise LookupError(f"two pinned printings of {card['name']}")
            chosen[oracle] = card
    for oracle, (reason, set_type) in out.items():
        if oracle not in groups:
            pool.dropped[reason] += 1
            if reason == NOT_LEGAL:
                pool.not_legal[set_type] += 1
    for oracle, found in sorted(groups.items()):
        ordered = sorted(found, key=released)
        pool.first[oracle] = first_of(ordered)
        pool.shown[oracle] = chosen.get(oracle) or choose(ordered)
    for row in deck:
        found = pool.deck.get(row.where)
        if found is None or display_name(found) != row.name:
            raise LookupError(
                f"deck printing {tuple(row)} matches no printing in the bulk data"
            )
        if row.name not in {display_name(c) for c in pool.shown.values()}:
            raise LookupError(
                f"deck printing {tuple(row)} is of a card not in the pool"
            )
    supplements.check(manifest, names, numbers, excluded)
    missing = set(pinned) - {
        (str(c["set"]), str(c["collector_number"])) for c in chosen.values()
    }
    if missing:
        raise LookupError(
            f"no pool card has the pinned printings of {[pinned[m] for m in missing]}"
        )
    return pool


def is_printed(card: Json) -> bool:
    """Whether a printing's own name and text, where Scryfall gives them, replace the
    oracle's: an English printing named otherwise (a non-English printing's are a
    translation)."""
    return card.get("lang", "en") == "en"


def raw_faces(card: Json) -> list[Json]:
    return cast(list[Json], card.get("card_faces") or [card])


def face_name(face: Json, printed: bool) -> str:
    return str(face.get("printed_name", face["name"]) if printed else face["name"])


def has_own_name(card: Json) -> bool:
    return is_printed(card) and any("printed_name" in f for f in raw_faces(card))


def display_name(card: Json) -> str:
    """The card's name as the engine knows it: its printed name where it has one, else
    Scryfall's."""
    if has_own_name(card):
        return " // ".join(face_name(f, True) for f in raw_faces(card))
    return str(card["name"])


def makes(part: Json) -> bool:
    """Whether a related card is a token or emblem. Scryfall lists a token as a "token" part,
    and an emblem as a "combo_piece" whose type is Emblem."""
    return part["component"] == "token" or str(part["type_line"]).startswith("Emblem")


def is_meld_part(part: Json) -> bool:
    return part["component"] in ("meld_part", "meld_result")


def meld_links(card: Json) -> Json | None:
    """The partner and result for a meld component. A meld result has its own face."""
    if card["layout"] != "meld":
        return None
    parts = [p for p in cast(list[Json], card.get("all_parts", [])) if is_meld_part(p)]
    if len(parts) != 3:
        raise ValueError(f"{card['name']}: expected three related meld records")
    result = next(p for p in parts if p["component"] == "meld_result")
    # Reprints can link to a different printing of the same meld component or result.
    if result["name"] == card["name"]:
        return None
    partner = next(
        p for p in parts if p["component"] == "meld_part" and p["name"] != card["name"]
    )
    return {"with": partner["name"], "into": result["name"]}


def made(card: Json) -> list[str]:
    """The Scryfall ids of the tokens and emblems a card makes."""
    out: list[str] = []
    for part in cast(list[Json], card.get("all_parts", [])):
        if makes(part) and part["id"] != card["id"]:
            linked = str(part["id"])
            out.append(TOKEN_PRINTINGS.get(linked, linked))
    return list(dict.fromkeys(out))


def token_parts(cards: Iterable[Json]) -> dict[str, list[str]]:
    """The tokens and emblems these cards make, by Scryfall id, with the cards making each."""
    makers: dict[str, list[str]] = {}
    for card in cards:
        for token in made(card):
            names = makers.setdefault(token, [])
            if card["name"] not in names:
                names.append(str(card["name"]))
    return makers


def engine_name(name: str, type_line: str, mana_cost: str = "") -> str:
    """A token's name as the engine and the rules have it: a token whose name is its subtypes
    is named for them "plus the word 'Token'" (CR 111.4), which Scryfall leaves off ("Samurai"
    for a Samurai Token). A token with a mana cost is a copy of a card and has the card's name,
    to which Scryfall adds the word for Gingerbrute. Any other token with a name of its own, or
    none, keeps it."""
    if mana_cost:
        return name.removesuffix(" Token")
    _, dash, subtypes = type_line.partition(" — ")
    if type_line.startswith("Token") and dash and subtypes == name:
        return f"{name} Token"
    return name


def store_faces(card: Json, token: bool) -> list[Json]:
    """A record's faces: each one's characteristics (CR 109.3) and the side its image is on."""
    printed = is_printed(card)
    out: list[Json] = []
    for index, face in enumerate(raw_faces(card)):
        name = face_name(face, printed)
        record: Json = {
            "name": (
                engine_name(
                    name, str(face.get("type_line", "")), str(face.get("mana_cost", ""))
                )
                if token
                else name
            )
        }
        for key in STORE_FACE_FIELDS:
            if key in face:
                record[key] = face[key]
        if printed and "printed_text" in face:
            record["oracle_text"] = face["printed_text"]
        if token and (correction := type_line_correction(name)) is not None:
            stale, current = correction
            if record.get("type_line") == stale:
                record["type_line"] = current
        # Scryfall can list a split card's combined colors without listing each half's, and an
        # Adventure's or preparation card's colors without listing its inset spell's. A spell is
        # the colors of its own mana symbols (CR 709.3b, 202.2).
        inset = index > 0 and card.get("layout") in ("adventure", "prepare")
        if card.get("layout") == "split" and "colors" not in face:
            record["colors"] = split_face_colors(str(face.get("mana_cost", "")))
        elif inset and "colors" not in face:
            # In the order of Scryfall's own lists.
            record["colors"] = sorted(split_face_colors(str(face.get("mana_cost", ""))))
        else:
            record["colors"] = face.get("colors", card.get("colors", []))
        if "color_indicator" in face:
            record["color_indicator"] = face["color_indicator"]
        # A double-faced card's back face has an image of its own; other faces share the
        # card's.
        own = index > 0 and "image_uris" in face
        record["side"] = "back" if own else "front"
        out.append(record)
    return out


def store_record(
    card: Json,
    token: bool,
    tokens: list[Json] | None = None,
    first: Json | None = None,
) -> Json:
    """A card's or token's record; a card's names its `first` printing's set and date."""
    faces = store_faces(card, token)
    name = display_name(card)
    color_identity = card.get("color_identity", [])
    if token and len(faces) == 1:
        name = str(faces[0]["name"])
        of = oracle_id(card)
        faces[0]["colors"] = token_colors(of, cast(list[str], faces[0]["colors"]))
        color_identity = token_colors(of, cast(list[str], color_identity))
    record: Json = {
        "name": name,
        "oracle_id": oracle_id(card),
        "scryfall_id": card["id"],
        "set": card["set"],
        "collector_number": card["collector_number"],
    }
    if first is not None:
        record["first_set"] = first["set"]
        record["first_released"] = first.get("released_at", "")
    record |= {
        "layout": card["layout"],
        "rarity": card.get("rarity", ""),
        "artist": card.get("artist", ""),
    }
    if "card_back_id" in card:
        record["card_back_id"] = card["card_back_id"]
    record["keywords"] = card.get("keywords", [])
    record["color_identity"] = color_identity
    if tokens:
        record["tokens"] = tokens
    if (meld := meld_links(card)) is not None:
        record["meld"] = meld
    record["faces"] = faces
    return record


def aliases(card: Json, record: Json) -> list[str]:
    """The other names a record answers to: each face's, and the oracle's where the printing
    has a name of its own."""
    names = [str(f["name"]) for f in cast(list[Json], record["faces"])]
    if has_own_name(card):
        names += [str(card["name"]), *(str(f["name"]) for f in raw_faces(card))]
    return [n for n in dict.fromkeys(names) if n != record["name"]]


@dataclass
class Built:
    """The store's lines, its card records and token records, each card's printing by every
    name it answers to, and counts."""

    lines: list[bytes] = field(default_factory=list)
    records: list[Json] = field(default_factory=list)
    tokens: list[Json] = field(default_factory=list)
    by_name: dict[str, Json] = field(default_factory=dict)
    counts: Counter[str] = field(default_factory=Counter)


def build_store(pool: Pool) -> Built:
    built = Built()
    tokens: dict[str, Json] = {}
    named: dict[str, list[tuple[Json, Json]]] = {}
    rooms = dungeon_rooms.measured()
    unprinted_tokens = unprinted_by_maker()
    for oracle, card in pool.shown.items():
        links: list[Json] = []
        for linked in made(card):
            if linked not in pool.by_id:
                built.counts["token links to no printing"] += 1
                continue
            token = tokens.setdefault(
                linked, store_record(pool.by_id[linked], token=True)
            )
            links.append({"name": token["name"], "scryfall_id": linked})
        for unprinted in unprinted_tokens.get(str(card["name"]), []):
            linked = str(unprinted["scryfall_id"])
            tokens.setdefault(linked, unprinted)
            links.append({"name": unprinted["name"], "scryfall_id": linked})
        record = store_record(card, False, links, pool.first[oracle])
        dungeon_rooms.add_rooms(record, rooms)
        named.setdefault(str(record["name"]), []).append((card, record))
    for name, found in named.items():
        if len(found) > 1:
            raise LookupError(f"two cards named {name}")
        card, record = found[0]
        built.lines.append(card_store.line("card", name, record))
        built.records.append(record)
        built.by_name[name] = card
    for name, found in named.items():
        card, record = found[0]
        for alias in aliases(card, record):
            if alias in named:
                built.counts["aliases shadowing a card"] += 1
                continue
            value: Json = {"alias": name, "scryfall_id": record["scryfall_id"]}
            built.lines.append(card_store.line("card", alias, value))
            built.by_name.setdefault(alias, card)
    for printing, engine_named in designation_printings(pool):
        record = store_record(printing, token=True)
        record["name"] = engine_named
        for face in cast(list[Json], record["faces"]):
            face["name"] = engine_named
        tokens.setdefault(str(printing["id"]), record)
    for linked, record in tokens.items():
        name = str(record["name"])
        built.lines.append(card_store.line("token", name, record))
        built.tokens.append(record)
        # An unprinted token has one face and no printing, so no other name.
        printing = pool.by_id.get(linked)
        for alias in aliases(printing, record) if printing else []:
            token_alias: Json = {"alias": name, "scryfall_id": linked}
            built.lines.append(card_store.line("token", alias, token_alias))
    for where, card in pool.deck.items():
        record = store_record(card, False)
        name = card_store.printing_name(*where)
        built.lines.append(card_store.line("printing", name, record))
    built.counts["cards"] = len(named)
    built.counts["tokens"] = len(tokens)
    return built


def designation_printings(pool: Pool) -> list[tuple[Json, str]]:
    """The first token printing of each of `DESIGNATION_TOKENS`, with the engine's name for it.
    A bulk file that has no such printing fails the run."""
    found: list[tuple[Json, str]] = []
    for scryfall_name, engine_named in DESIGNATION_TOKENS.items():
        printings_of = [
            c
            for c in pool.by_id.values()
            if c["name"] == scryfall_name and c["layout"] == "token"
        ]
        if not printings_of:
            raise LookupError(f"the bulk file has no token printing of {scryfall_name}")
        first = min(printings_of, key=lambda c: (str(c["released_at"]), str(c["id"])))
        found.append((first, engine_named))
    return found


def sample(path: Path, bulk: Path, built: Built, pool: Pool, names: list[str]) -> None:
    """Writes the tests' fixture: the printings of the decks' cards, the pinned ones and the
    supplement manifest's, with their first printings, the designation tokens' printings, and every printing of each of
    `names`, pruned, one per line.
    """
    pinned = [n for n in printings(PRINTINGS) if n in built.by_name]
    decked = [row.name for row in deck_printings()]
    manifest = supplements.load()
    listed = [e.name for e in manifest.values() if e.name in built.by_name]
    wanted_names = dict.fromkeys(implemented_names() + pinned + decked + listed)
    shown = [built.by_name[n] for n in wanted_names]
    firsts = {str(pool.first[oracle_id(c)]["id"]) for c in shown}
    ids = {str(c["id"]) for c in shown} | firsts | set(token_parts(shown))
    ids |= {str(c["id"]) for c in pool.deck.values()}
    ids |= {str(c["id"]) for c in pool.attractions.values()}
    ids |= {str(c["id"]) for c in pool.sheets.values()}
    ids |= {str(c["id"]) for c, _ in designation_printings(pool)}
    wanted = set(names)
    with path.open("w", encoding="utf-8", newline="\n") as out:
        for raw in scryfall.objects(bulk):
            if raw["id"] in ids or raw["name"] in wanted:
                out.write(json.dumps(pruned(raw), ensure_ascii=False) + "\n")


def report(pool: Pool, built: Built) -> None:
    def say(text: str) -> None:
        print(f"cards: {text}", file=sys.stderr)

    say(f"kept {built.counts['cards']} cards and {built.counts['tokens']} tokens")
    for reason, count in sorted(pool.dropped.items()):
        say(f"dropped {count} cards: {reason}")
    detail = ", ".join(f"{t} {n}" for t, n in pool.not_legal.most_common())
    say(f"  {NOT_LEGAL}, by set type: {detail}")
    for what in ("aliases shadowing a card", "token links to no printing"):
        if built.counts[what]:
            say(f"{what}: {built.counts[what]}")


def cards(args: argparse.Namespace) -> int:
    store = Path(args.store)
    if args.languages:
        card_images.build_from_cli(store, args.all_bulk, args.refresh)
        return 0
    bulk = (
        Path(args.bulk)
        if args.bulk
        else scryfall.bulk_file("default_cards", args.refresh)
    )
    pool = read_pool(
        scryfall.objects(bulk),
        printings(PRINTINGS),
        exclusions(EXCLUSIONS),
        deck_printings(),
        supplements.load(),
    )
    built = build_store(pool)
    report(pool, built)
    if args.sample:
        sample(Path(args.sample), bulk, built, pool, args.names)
        print(f"cards: wrote {args.sample}", file=sys.stderr)
        return 0
    if problems := card_store.face_errors(built.lines):
        for problem in problems:
            print(f"cards: {problem}", file=sys.stderr)
        return 1
    supplement_rows = supplements.catalog(pool.attractions, pool.sheets)
    card_store.write(store, built.lines)
    supplements.write(store.parent / supplements.CATALOG.name, supplement_rows)
    groups = set_groups.update(store.parent / set_groups.GROUPS.name, built.records)
    card_faces = [f for r in built.records for f in cast(list[Json], r["faces"])]
    token_faces = [f for r in built.tokens for f in cast(list[Json], r["faces"])]
    texts = [str(f.get("oracle_text", "")) for f in card_faces]
    type_lines = [str(f.get("type_line", "")) for f in card_faces + token_faces]
    found = catalogs.fetch(args.refresh)
    catalogs.write(store.parent / catalogs.CATALOGS.name, found, texts, type_lines)
    msg = f"cards: wrote {store} and, beside it, {len(groups)} set groups"
    print(msg, file=sys.stderr)
    if args.all_bulk or not args.bulk:
        card_images.build_from_cli(store, args.all_bulk, args.refresh)
    return 0


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = sub.add_parser("cards", help="build the card store from Scryfall's bulk data")
    p.add_argument(
        "--store",
        default=str(card_store.STORE),
        help="the card store; set-groups.json, catalogs.json, supplements.json and "
        "cards-<lang>.bin go beside it",
    )
    source = p.add_mutually_exclusive_group()
    source.add_argument(
        "--refresh", action="store_true", help="download new bulk files"
    )
    source.add_argument("--bulk", metavar="FILE", help="read this bulk file instead")
    p.add_argument(
        "--all-bulk", metavar="FILE", help="read this all_cards file instead"
    )
    p.add_argument(
        "--languages", action="store_true", help="rebuild only language tables"
    )
    p.add_argument("--sample", metavar="FILE", help="write the tests' fixture instead")
    p.add_argument("names", nargs="*", metavar="NAME")
    p.set_defaults(func=cards)
