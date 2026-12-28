"""The card files under `engine/cards` and the cards they define, read as text: nothing is built.

A card's file is `engine/cards/<crate>/<set module>/<card module>.rs` (set_groups.py), and no list
of them is kept: this finds each file's card in the card store by the set and module of its
path, as the set crates' build scripts do (`vellum_card_build`), and gives the constants of
`vellum_cards::names`, which that crate's build script writes for the cards of the decklists in
`docs/sample-decks`, the basic lands and every card with a file.
"""

from __future__ import annotations

import functools
import hashlib
import json
import re
import tempfile
from collections.abc import Iterable, Iterator
from io import BufferedReader
from pathlib import Path
from typing import cast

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


def read_cached_body(name: str, key: str) -> bytes | None:
    try:
        cache = paths.cache_root() / "ignite" / name
        header, _, body = cache.read_bytes().partition(b"\n")
        if header == f"{key} {hashlib.sha256(body).hexdigest()}".encode():
            return body
    except OSError:
        pass
    return None


def write_cached_body(name: str, key: str, body: bytes) -> None:
    # Publish the key and output together. Concurrent listings can evict one another.
    try:
        cache = paths.cache_root() / "ignite" / name
        cache.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=cache.parent) as directory:
            pending = Path(directory) / cache.name
            pending.write_bytes(
                f"{key} {hashlib.sha256(body).hexdigest()}\n".encode() + body
            )
            pending.replace(cache)
    except OSError:
        pass


def store_digest(store: card_store.Store) -> bytes:
    store.file.seek(0)
    return hashlib.file_digest(cast(BufferedReader, store.file), "sha256").digest()


class Inventory:
    """Keep card-store lookups across processes and checkouts with identical store contents."""

    def __init__(self, store: card_store.Store) -> None:
        self.store: card_store.Store = store
        self.content: bytes = store_digest(store)
        key = hashlib.sha256(self.content)
        for module in (__file__, card_store.__file__, set_groups.__file__):
            key.update(hashlib.sha256(Path(module).read_bytes()).digest())
        self.key: str = key.hexdigest()

    def spellings(self) -> dict[str, tuple[str, ...]]:
        cache = "card-spellings-v1"
        if (body := read_cached_body(cache, self.key)) is not None:
            kept = cast(dict[str, list[str]], json.loads(body))
            return {module: tuple(names) for module, names in kept.items()}

        spellings = names_by_module(self.store)
        self._save(cache, self.key, spellings)
        return spellings

    def names(self, selected: list[Path], *, whole: bool) -> list[str | None]:
        """Resolve live paths supplied by the caller, keeping complete inventories.

        Card source is unnecessary for this lookup. A file's set and module come from its
        path, and the store supplies the name, including both halves of a split card.
        """
        cache = "card-inventory-v1"
        key: str | None = None
        if whole:
            paths_json = json.dumps([path.as_posix() for path in selected]).encode()
            key = hashlib.sha256(self.key.encode() + paths_json).hexdigest()
            if (body := read_cached_body(cache, key)) is not None:
                return cast(list[str | None], json.loads(body))

        spellings = self.spellings()
        names = [
            record[0] if (record := record_of(path, self.store, spellings)) else None
            for path in selected
        ]
        if key is not None:
            self._save(cache, key, names)
        return names

    def _save(self, cache: str, key: str, value: object) -> None:
        # Use the same open store throughout and avoid publishing after an in-place rewrite.
        if store_digest(self.store) == self.content:
            write_cached_body(
                cache, key, json.dumps(value, separators=(",", ":")).encode()
            )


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
