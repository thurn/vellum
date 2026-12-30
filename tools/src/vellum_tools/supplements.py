"""The supplements a deck can hold beside its cards: the Attraction deck (CR 717) and the sticker
sheets (CR 123) of Unfinity.

data/supplement-manifest.json is the reviewed list of what `vl cards` admits for them, keyed by
Oracle id: each entry's English `name`, the `set` it comes from and its `role`:

- `main`: a card that uses Attractions or stickers. It is an ordinary card of the pool.
- `attraction`: an Attraction. It is a card of the pool, and each of its `printings` (collector
  numbers) lights its own numbers, so a deck names a printing.
- `sheet`: a sticker sheet, whose one `printings` entry is its insert number. An insert is not a
  card: it never gets a store record.

A run fails when the bulk file lacks an entry, has it under another name, or has other printings
of an Attraction or sheet in its set than the listed ones. A card that
data/card-pool-exclusions.json names is left out all the same.

`vl cards` writes data/supplements.json beside the card store:

- `attractions`: one row for each printing, sorted by set and collector number (`set`,
  `collector_number`, `scryfall_id`, `oracle_id`, `name`, `lights`). `lights` is a six-bit mask:
  bit n−1 is set when the number n is lit (CR 717.3).
- `sheets`: one row for each insert, sorted by its number (`number`, `scryfall_id`, `oracle_id`,
  `name`, `artist`, `oracle_text`).
"""

from __future__ import annotations

import json
import re
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from . import paths

MANIFEST: Path = paths.REPO / "data" / "supplement-manifest.json"
CATALOG: Path = paths.REPO / "data" / "supplements.json"
SHEET_SET = "sunf"
UNLISTED_SHEET = "a sticker sheet outside the supplement manifest"

Json = dict[str, object]
# A printing: set code and collector number.
Where = tuple[str, str]


@dataclass(frozen=True)
class Entry:
    """A manifest entry."""

    name: str
    set: str
    role: str
    printings: tuple[str, ...] = ()


Manifest = dict[str, Entry]


def load(path: Path = MANIFEST) -> Manifest:
    entries = cast(dict[str, Json], json.loads(path.read_text(encoding="utf-8")))
    return {
        oracle: Entry(
            str(entry["name"]),
            str(entry["set"]),
            str(entry["role"]),
            tuple(cast(list[str], entry.get("printings", []))),
        )
        for oracle, entry in entries.items()
    }


def is_sheet(card: Json) -> bool:
    """Whether a printing is filed with Unfinity's sticker sheet inserts."""
    return card.get("set") == SHEET_SET


def listed_sheet(card: Json, entry: Entry | None) -> bool:
    return (
        entry is not None
        and entry.role == "sheet"
        and card.get("type_line") == "Stickers"
        and card.get("set") == entry.set
        and card.get("collector_number") in entry.printings
    )


def light_mask(card: Json) -> int:
    """An Attraction printing's lit numbers as a mask. Every Attraction lights 6 and none
    lights 1 (CR 717.3)."""
    lights = cast(list[object], card.get("attraction_lights") or [])
    valid = (
        all(type(n) is int and 2 <= n <= 6 for n in lights)
        and len(set(lights)) == len(lights)
        and 6 in lights
    )
    if not valid:
        where = f"{card.get('set')}/{card.get('collector_number')}"
        raise ValueError(f"{card.get('name')} ({where}): invalid lights {lights}")
    return sum(1 << (cast(int, n) - 1) for n in lights)


def check(
    manifest: Manifest,
    names: dict[str, set[str]],
    found: dict[str, list[str]],
    excluded: dict[str, str],
) -> None:
    """Holds the bulk file to the manifest. `names` holds, by Oracle id, the names of the
    entry's printings in its set, and `found` their collector numbers."""
    problems: list[str] = []
    for oracle, entry in manifest.items():
        if entry.name in excluded:
            continue
        seen = names.get(oracle, set())
        if not seen:
            problems.append(f"no printing of {entry.name} in {entry.set} ({oracle})")
            continue
        if seen != {entry.name}:
            problems.append(f"{entry.name} is named {sorted(seen)} in the bulk file")
        if entry.role == "main":
            continue
        numbers = found.get(oracle, [])
        if sorted(numbers) != sorted(entry.printings):
            problems.append(
                f"{entry.name}: printings {sorted(numbers)}, "
                f"listed {sorted(entry.printings)}"
            )
    if problems:
        raise LookupError("supplement manifest: " + "; ".join(problems))


def number_order(collector_number: str) -> tuple[int, str]:
    """Orders collector numbers by their number, then their letter."""
    digits = re.match(r"\d*", collector_number)
    lead = digits.group() if digits else ""
    return (int(lead or 0), collector_number[len(lead) :])


def catalog(attractions: dict[Where, Json], sheets: dict[Where, Json]) -> Json:
    """data/supplements.json's contents, from the printings the manifest lists."""

    def row(card: Json) -> Json:
        return {
            "scryfall_id": card["id"],
            "oracle_id": card["oracle_id"],
            "name": card["name"],
        }

    ordered = sorted(attractions, key=lambda w: (w[0], number_order(w[1])))
    return {
        "rule": "Written by `just cards`; tools/src/vellum_tools/supplements.py specifies it.",
        "attractions": [
            {
                "set": where[0],
                "collector_number": where[1],
                **row(attractions[where]),
                "lights": light_mask(attractions[where]),
            }
            for where in ordered
        ],
        "sheets": [
            {
                "number": int(where[1]),
                **row(sheets[where]),
                "artist": sheets[where].get("artist", ""),
                "oracle_text": sheets[where].get("oracle_text", ""),
            }
            for where in sorted(sheets, key=lambda w: int(w[1]))
        ],
    }


def write(path: Path, data: Json) -> None:
    text = json.dumps(data, indent=2, ensure_ascii=False) + "\n"
    if not path.exists() or path.read_text(encoding="utf-8") != text:
        path.write_text(text, encoding="utf-8")
