"""The card files under `engine/cards` and the cards they define, read as text: nothing is built.

A card's file is `engine/cards/<crate>/<set module>/<card module>.rs` (set_groups.py), and no list
of them is kept: this finds each file's card in the card store by the set and module of its
path, as the set crates' build scripts do (`vellum_card_build`), and gives the constants of
`vellum_cards::names`, which that crate's build script writes for the cards of the decklists in
`docs/sample-decks`, the basic lands and every card with a file.
"""

from __future__ import annotations

import functools
import re
from collections.abc import Iterable, Iterator
from pathlib import Path

from . import card_store, paths, set_groups

CARDS: Path = set_groups.CARDS
DECKS: Path = paths.REPO / "docs" / "sample-decks"
BASIC_LANDS = ("Plains", "Island", "Swamp", "Mountain", "Forest")
# A card's file by its path from the repository's root: its crate, set and card modules. A
# crate's own `lib.rs` and `build.rs` sit a directory higher.
FILE: re.Pattern[str] = re.compile(r"^engine/cards/(\w+)/(\w+)/(\w+)\.rs$")
# A decklist's line: `<count> <name>`.
DECK_LINE: re.Pattern[str] = re.compile(r"^\d+ (.+?)\s*$", re.M)


def files(root: Path = CARDS) -> list[Path]:
    """Every card file under `root`, in the registry's order: crate, set, card."""
    return sorted(root.glob("*/*/*.rs"))


@functools.cache
def spelled(store: Path = card_store.STORE) -> dict[str, tuple[str, ...]]:
    """The names the store answers to, cards' and their faces', by `set_groups.card_module`."""
    with card_store.Store(store) as opened:
        return names_by_module(opened)


def names_by_module(
    store: card_store.Store, wanted: set[str] | None = None
) -> dict[str, tuple[str, ...]]:
    found: dict[str, list[str]] = {}
    for name in store.names("card"):
        module = set_groups.card_module(name)
        if wanted is None or module in wanted:
            found.setdefault(module, []).append(name)
    return {module: tuple(names) for module, names in found.items()}


def record_of(
    path: Path, store: card_store.Store, modules: dict[str, tuple[str, ...]]
) -> tuple[str, card_store.Json] | None:
    for name in modules.get(path.stem, ()):
        record = store.card(name)
        if (
            record
            and set_groups.set_module(str(record["first_set"])) == path.parent.name
        ):
            return name, record
    return None


def name_of(path: Path, store: card_store.Store) -> str | None:
    """The card whose file `path` is: the one spelled as its module that was first printed in
    its directory's set; None if the store has none."""
    found = record_of(path, store, spelled(store.path))
    return found[0] if found else None


def implemented(
    root: Path = CARDS,
    store: Path = card_store.STORE,
    *,
    crates: set[str] | None = None,
) -> dict[str, Path]:
    """Each implemented card's file by name, optionally from a selection of set crates."""
    selected = (
        files(root)
        if crates is None
        else sorted(
            path
            for crate in root.glob("*")
            if crate.name in crates
            for path in crate.glob("*/*.rs")
        )
    )
    with card_store.Store(store) as opened:
        named = ((name_of(path, opened), path) for path in selected)
        return {name: path for name, path in named if name is not None}


def records_in(
    changed: Iterable[str], root: Path, store: card_store.Store
) -> Iterator[tuple[str, card_store.Json]]:
    """The names and records for these changed paths, in order and once per name."""
    files = [
        root / rel for rel in changed if FILE.match(rel) and (root / rel).is_file()
    ]
    if files:
        modules = names_by_module(store, {path.stem for path in files})
        seen: set[str] = set()
        for path in files:
            if (found := record_of(path, store, modules)) and found[0] not in seen:
                seen.add(found[0])
                yield found


def cards_in(changed: Iterable[str], root: Path = paths.REPO) -> list[str]:
    """The cards whose files are among `changed` (paths from `root`), in order and once each.
    A deleted file and a crate's own files name no card."""
    with card_store.Store() as store:
        return [name for name, _ in records_in(changed, root, store)]


def deck_names(decks: Path = DECKS) -> list[str]:
    """The cards of every decklist, main deck and sideboard, each once."""
    lists = sorted(decks.glob("*.txt"))
    return list(
        dict.fromkeys(n for p in lists for n in DECK_LINE.findall(p.read_text()))
    )


def constants(root: Path = CARDS, decks: Path = DECKS) -> dict[str, str]:
    """The constants of `vellum_cards::names`, each with its card's name."""
    names = [*deck_names(decks), *BASIC_LANDS, *implemented(root)]
    return {set_groups.constant(name): name for name in names}
