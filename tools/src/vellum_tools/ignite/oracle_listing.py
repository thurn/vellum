"""The `oracle` family's listing, made incremental by a cache of each scenario's export.

`vellum_scenario dump` writes one scenario per line of JSON. The listing needs each scenario's
export digest (`oracle_exports.Exports.keys`): a hash of the XMage method and Forge input the
exporters build from the line. Exporting the whole pool took most of a listing and grows with
every card, while a landing changes the lines of only the cards it touches. So each line's
digest is kept in a SQLite file, `$VELLUM_CACHE/oracles/ignite/exports.sqlite`, under two keys:

- `entry_hash`, a hash of the line's bytes and of the scenario's place among its card's
  scenarios in the dump, which the XMage method's name carries (`xmage_export.export_all`);
- `exporter_key`, a hash of everything else an export reads: the source of the modules that
  build exports (the Python modules in the family's `digest_inputs`, and `oracle_exports`),
  the data files they read (`EXPORT_DATA`) and both engines' sides (`oracle.side`), whose pins
  decide which cards XMage implements.

A line whose keys hit gives its digest without being exported. A line that misses is held, as
bytes, only until it is exported with others in a batch of `BATCH`, and its digest is stored.
Each row records the day it was last used, and a listing deletes the rows no listing has used
in `KEEP_DAYS` days.
"""

from __future__ import annotations

import hashlib
import json
import sqlite3
import time
import tomllib
from collections.abc import Callable, Iterable, Iterator, Sequence
from contextlib import contextmanager
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from .. import oracle_exports, oracles

# The lines exported together. Each export loads the faces of the cards its scenarios name
# from the card store, so a batch shares that cost.
BATCH = 256

# How long a row no listing has used is kept. A tree that starts from a commit two weeks old
# relists from scratch.
KEEP_DAYS = 14

# The data files the exporters read beside the scenario's line: each card's faces and Oracle
# text (`card_store.STORE`), and the tables `catalogs` and `set_groups` load.
EXPORT_DATA: tuple[str, ...] = (
    "data/card-store.tsv",
    "data/catalogs.json",
    "data/set-groups.json",
)

# The modules whose code builds an export and is not among the family's `digest_inputs`.
EXPORT_MODULES: tuple[str, ...] = ("tools/src/vellum_tools/oracle_exports.py",)

# Exports `entries`, each at its place among its card's scenarios in `indices`, and gives
# each one's digest by label (`oracle.exported`).
Export = Callable[[list[dict[str, object]], list[int]], dict[str, str]]


def path() -> Path:
    return oracles.root() / "ignite" / "exports.sqlite"


def exporter_key(repo: Path, sides: Sequence[str]) -> str:
    """A hash of what every export reads besides its line (see the module's docstring)."""
    manifest = tomllib.loads((repo / "ignite" / "checks" / "oracle.toml").read_text())
    declared = cast(list[str], manifest["family"]["oracle"]["digest_inputs"])
    modules = [
        p
        for p in declared
        if p.startswith("tools/src/vellum_tools/")
        and p.endswith(".py")
        and not p.startswith("tools/src/vellum_tools/ignite/")
    ]
    digest = hashlib.sha256()
    for name in sorted({*modules, *EXPORT_MODULES, *EXPORT_DATA}):
        file = repo / name
        digest.update(name.encode() + b"\0")
        digest.update(file.read_bytes() if file.is_file() else b"missing")
        digest.update(b"\0")
    for side in sides:
        digest.update(side.encode() + b"\0")
    return digest.hexdigest()


class Cache:
    """The rows of `exports.sqlite`: each line's digest by its two keys, and the day a listing
    last used it."""

    def __init__(self, db: sqlite3.Connection, key: str) -> None:
        self.db = db
        self.key = key
        self.today = int(time.time()) // 86400
        self.exported = 0

    @staticmethod
    @contextmanager
    def open(file: Path, key: str) -> Iterator[Cache]:
        file.parent.mkdir(parents=True, exist_ok=True)
        # Listings in several trees share the file; a writer waits for another's batch.
        db = sqlite3.connect(file, timeout=600)
        try:
            db.execute("PRAGMA journal_mode=WAL")
            db.execute(
                "CREATE TABLE IF NOT EXISTS exports (entry_hash TEXT NOT NULL, "
                "exporter_key TEXT NOT NULL, export TEXT NOT NULL, used INTEGER NOT NULL, "
                "PRIMARY KEY (entry_hash, exporter_key)) WITHOUT ROWID"
            )
            db.commit()
            yield Cache(db, key)
        finally:
            db.close()

    def get(self, hashes: Sequence[str]) -> dict[str, str]:
        """The digests the cache holds for `hashes`, marking each row used today."""
        found: dict[str, str] = {}
        stale: list[str] = []
        for start in range(0, len(hashes), 500):
            part = list(hashes[start : start + 500])
            marks = ",".join("?" * len(part))
            rows = self.db.execute(
                "SELECT entry_hash, export, used FROM exports "
                f"WHERE exporter_key = ? AND entry_hash IN ({marks})",
                [self.key, *part],
            )
            for entry_hash, export, used in rows:
                found[entry_hash] = export
                if used < self.today:
                    stale.append(entry_hash)
        if stale:
            self.db.executemany(
                "UPDATE exports SET used = ? WHERE entry_hash = ? AND exporter_key = ?",
                [(self.today, h, self.key) for h in stale],
            )
            self.db.commit()
        return found

    def put(self, rows: Iterable[tuple[str, str]]) -> None:
        self.db.executemany(
            "INSERT OR REPLACE INTO exports VALUES (?, ?, ?, ?)",
            [(h, self.key, export, self.today) for h, export in rows],
        )
        self.db.commit()

    def prune(self) -> None:
        self.db.execute("DELETE FROM exports WHERE used < ?", (self.today - KEEP_DAYS,))
        self.db.commit()


@dataclass
class Listed:
    """One line of the dump: what the listing keeps of its scenario (`entry`), its
    `entry_hash`, its place among its card's scenarios, and its digest once known. `line`
    holds the line's bytes from a cache miss until it is exported."""

    entry: dict[str, object]
    entry_hash: str
    index: int
    export: str | None = None
    line: bytes | None = None


def read(
    lines: Iterable[bytes],
    cache: Cache,
    export: Export,
    keep: Callable[[dict[str, object]], dict[str, object]],
    eager: bool,
) -> list[Listed]:
    """Every line of the dump `lines` gives, with its digest from the cache where it has one.
    `keep` gives what of a scenario the listing needs to choose and name its checks. With
    `eager`, every miss is exported as soon as a batch of them is held, for a listing that
    wants every scenario; otherwise a miss is held until `finish` is given the ones chosen.
    """
    counters: dict[str, int] = {}
    found: list[Listed] = []
    unread: list[Listed] = []
    held: list[Listed] = []

    def look_up() -> None:
        hits = cache.get([item.entry_hash for item in unread])
        for item in unread:
            if (hit := hits.get(item.entry_hash)) is not None:
                item.export, item.line = hit, None
            else:
                held.append(item)
        unread.clear()
        if eager and len(held) >= BATCH:
            finish(held, cache, export)
            held.clear()

    for raw in lines:
        line = raw.rstrip(b"\r\n")
        if not line:
            continue
        entry = cast(dict[str, object], json.loads(line))
        card = str(entry["card"])
        counters[card] = counters.get(card, 0) + 1
        index = counters[card]
        entry_hash = hashlib.sha256(b"%d\n" % index + line).hexdigest()
        item = Listed(keep(entry), entry_hash, index, line=line)
        found.append(item)
        unread.append(item)
        if len(unread) >= BATCH:
            look_up()
    look_up()
    if eager:
        finish(held, cache, export)
    return found


def finish(chosen: Sequence[Listed], cache: Cache, export: Export) -> None:
    """Exports each of `chosen` whose digest is not known yet, a batch at a time, and stores
    the digests."""
    missing = [item for item in chosen if item.export is None]
    for start in range(0, len(missing), BATCH):
        part = missing[start : start + BATCH]
        entries = [
            cast(dict[str, object], json.loads(cast(bytes, item.line))) for item in part
        ]
        keys = export(entries, [item.index for item in part])
        for item, entry in zip(part, entries):
            item.export, item.line = keys[oracle_exports.label(entry)], None
        cache.put((item.entry_hash, cast(str, item.export)) for item in part)
        cache.exported += len(part)
