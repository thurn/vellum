"""Keep the Java and Forge inputs shared by oracle listings and compatible batches."""

from __future__ import annotations

import hashlib
import json
import sqlite3
import zlib
from collections import Counter
from collections.abc import Callable, Sequence
from contextlib import closing, nullcontext
from dataclasses import dataclass
from pathlib import Path
from typing import Any, cast

from .. import (
    card_store,
    oracle_exports,
    oracle_runner,
    oracles,
    scenario_names,
    xmage_java,
)
from . import oracle_listing

Entry = dict[str, object]
# A separate budget from listing digests, pages and dumps. Large runs may evict
# old exports, which are regenerated if a later batch needs them.
CACHE_BYTES = 64 << 20


@dataclass
class Batch:
    entries: list[Entry]
    names: list[str]
    keys: list[str]
    hits: dict[str, Entry]

    @classmethod
    def read(
        cls,
        db: sqlite3.Connection,
        engine: oracles.Oracle,
        repo: Path,
        exporter: str,
        records: oracle_listing.Records,
        entries: list[Entry],
        indices: Sequence[int],
        encoded: dict[int, str],
    ) -> Batch:
        """The batch of one engine. `encoded` holds each scenario's JSON by the
        object's `id`, so that the two engines' batches serialize a scenario once.
        """
        if not entries:
            return cls([], [], [], {})
        names = scenario_names.named_cards(entries)
        side = oracle_runner.side_hash(repo, engine.name, engine.commit)
        context = [exporter, engine.name, side, names]
        prefix = hashlib.sha256(json.dumps(context).encode())
        prefix.update(records.digest_names(names))

        keys = []
        hits = {}
        for entry, index in zip(entries, indices, strict=True):
            digest = prefix.copy()
            if (text := encoded.get(id(entry))) is None:
                text = json.dumps(entry, separators=(",", ":"))
                encoded[id(entry)] = text
            # The bytes of `[index, entry]`, which saved exports are keyed by.
            digest.update(f"[{index},{text}]".encode())
            key = digest.hexdigest()
            keys.append(key)
            row = db.execute(
                "SELECT payload FROM prepared WHERE key = ?", (key,)
            ).fetchone()
            if row is not None:
                hits[key] = json.loads(zlib.decompress(row[0]))
        return cls(entries, names, keys, hits)

    def missing(self) -> list[int]:
        return [i for i, key in enumerate(self.keys) if key not in self.hits]

    def add(self, values: dict[str, Entry]) -> list[tuple[str, bytes]]:
        """Fill the misses and return the rows to persist after both engines export."""
        rows = []
        for i in self.missing():
            key = self.keys[i]
            self.hits[key] = value = values[oracle_exports.label(self.entries[i])]
            rows.append((key, zlib.compress(json.dumps(value).encode(), 1)))
        return rows

    def ordered(self) -> list[Entry]:
        return [self.hits[key] for key in self.keys]


def xmage_indices(entries: Sequence[Entry]) -> list[int]:
    """The method numbers XMage assigns to an unindexed batch, in its original order."""
    counters: Counter[str] = Counter()
    indices = []
    for entry in entries:
        card = str(entry["card"])
        counters[card] += 1
        indices.append(counters[card])
    return indices


# The cache key, XMage's faces and Forge's faces each look up the batch's cards, through
# store handles of their own.
@card_store.cached_reads()
def prepare(
    repo: Path | None,
    xmage: list[Entry],
    forge: list[Entry],
    indices: Sequence[int] | None = None,
    cards: Callable[[], set[str]] | None = None,
    exporter: str | None = None,
    *,
    classify_failures: bool = False,
) -> oracle_exports.Exports:
    """Reuse only the inputs an engine would generate for this batch.

    The cards and their tokens are loaded jointly by each exporter. Key that
    context as well as the individual scenario so that a different batch
    cannot reuse an export made with conflicting facts for a shared name.
    XMage's method number is also an input. Forge's refusals are kept alongside
    its runnable inputs so a cache hit reports the same checks as a fresh export.
    """
    checkout = oracles.checkout(oracles.XMAGE)
    manifest = repo / "ignite/checks/oracle.toml" if repo is not None else None
    if (
        classify_failures
        or repo is None
        or manifest is None
        or not manifest.is_file()
        or any(
            len({oracle_exports.label(e) for e in batch}) < len(batch)
            for batch in (xmage, forge)
        )
    ):
        return oracle_exports.Exports.prepare(
            xmage,
            checkout,
            indices=indices,
            cards=cards() if cards and xmage else None,
            forge_entries=forge,
            classify_failures=classify_failures,
        )

    key = exporter or oracle_listing.exporter_key(
        repo, [engine.commit for engine in oracles.ORACLES]
    )
    if indices is None:
        indices = xmage_indices(xmage)
    path = oracle_listing.path().with_suffix(".prepared-v1.sqlite")
    path.parent.mkdir(parents=True, exist_ok=True)
    store_path = repo / oracle_listing.STORE
    store = card_store.Store(store_path) if store_path.is_file() else None
    with (
        closing(store) if store is not None else nullcontext(),
        closing(sqlite3.connect(path, timeout=600)) as db,
    ):
        db.execute("PRAGMA journal_mode=WAL")
        db.execute(
            "CREATE TABLE IF NOT EXISTS prepared "
            "(key TEXT PRIMARY KEY, payload BLOB NOT NULL)"
        )
        records = oracle_listing.Records(store)
        encoded: dict[int, str] = {}
        java = Batch.read(
            db, oracles.XMAGE, repo, key, records, xmage, indices, encoded
        )
        scripts = Batch.read(
            db, oracles.FORGE, repo, key, records, forge, [0] * len(forge), encoded
        )
        xm_misses, forge_misses = java.missing(), scripts.missing()
        if xm_misses or forge_misses:
            prepared = oracle_exports.Exports.prepare(
                [xmage[i] for i in xm_misses],
                checkout,
                [indices[i] for i in xm_misses],
                cards() if cards and xm_misses else None,
                forge_entries=[forge[i] for i in forge_misses],
                xmage_names=java.names,
                forge_names=scripts.names,
            )
            rows = java.add(
                {f"{e.card} / {e.scenario}": vars(e) for e in prepared.xmage}
            )
            forge_rows: dict[str, Entry] = {
                oracle_exports.label(e): cast(Entry, {"input": e, "skipped": skipped})
                for batch, skipped in (
                    (prepared.forge, False),
                    (prepared.skipped, True),
                )
                for e in batch
            }
            rows.extend(scripts.add(forge_rows))
            with db:
                db.executemany("INSERT OR REPLACE INTO prepared VALUES (?, ?)", rows)
                db.execute(
                    "DELETE FROM prepared WHERE rowid IN (SELECT rowid FROM "
                    "(SELECT rowid, SUM(length(payload)) OVER (ORDER BY rowid DESC) AS total "
                    "FROM prepared) WHERE total > ?)",
                    (CACHE_BYTES,),
                )

    forge_exports, skipped_exports = [], []
    for item in scripts.ordered():
        target = skipped_exports if item["skipped"] else forge_exports
        target.append(cast(Entry, item["input"]))
    return oracle_exports.Exports(
        [xmage_java.Export(**cast(dict[str, Any], item)) for item in java.ordered()],
        forge_exports,
        skipped_exports,
    )
