"""The `oracle` family's listing, made incremental by a cache of each scenario's export.

`vellum_scenario dump` writes one scenario per line of JSON. The listing needs each scenario's
export digest (`oracle_exports.Exports.keys`): a hash of the XMage method and Forge input the
exporters build from the line. Exporting the whole pool took most of a listing and grows with
every card, while a landing changes the lines of only the cards it touches. So each line's
digest is kept in a SQLite file, `$VELLUM_CACHE/oracles/ignite/exports.sqlite`, under two keys:

- `entry_hash`, a hash of the line's bytes, of the scenario's place among its card's
  scenarios in the dump, which the XMage method's name carries (`xmage_export.export_all`),
  and of the card store's records for the cards the line names (`Records`);
- `exporter_key`, a hash of everything else an export reads: the source of the modules that
  build exports (the Python modules in the family's `digest_inputs`, and `oracle_exports`),
  the data files they read (`EXPORT_DATA`) and both engines' pinned commits, which decide
  which cards XMage implements. The Java harness files are left out: they play an export and
  build none of it, and each check's digest covers its engine's own (`oracle.side`). With them
  in the key, an edit to a harness exported every scenario again, and dumped them all again
  though the binary had not changed.

The card store is not hashed whole: it changes whenever any card is added or refreshed, and
with it in `exporter_key` every such change exported every scenario again.

A line whose keys hit gives its digest without being exported. A line that misses keeps its
parsed scenario until selection or export. Export workers process batches of misses, and the
listing process stores the digests. Each row records the day it was last used, and a listing
deletes the rows no listing has used in `KEEP_DAYS` days.

The nightly dump chooses witnesses before it writes its first line. It takes pages of whole
cards so even this work survives a retry. Each complete page stores only the ordered listing
fields and export digests. The adapter still computes file paths and exceptions on every run.
The `oracle` and `oracle-nightly` families want the same pages, and Ignite lists both at once
when a name matches checks of both, so one listing of a build's pages runs at a time and the
next reads what it saved.

A listing narrowed to some cards, and a `run` of named checks, keep each card's lines of the
dump, compressed, under the hash of everything the dump reads (`Cache.card_dump`). A later
request dumps only the cards that no earlier one did, so two requests that share cards generate
them once. A candidate listing, which reads every card, keeps its whole dump instead
(`saved_dump`). Any change to the binary, the card store or the exporters dumps again, which is
how added and removed scenarios are found. No verdict of an oracle is kept here: every check Ignite asks for is played.
"""

from __future__ import annotations

import gzip
import hashlib
import io
import json
import os
import sqlite3
import sys
import time
import tomllib
import zlib
from collections import deque
from collections.abc import Callable, Iterable, Iterator, Sequence
from concurrent.futures import Future, ProcessPoolExecutor
from contextlib import contextmanager
from dataclasses import dataclass
from multiprocessing import get_context
from pathlib import Path
from typing import cast

from .. import card_store, oracle_exports, oracles, scenario_names, system
from . import oracle_seeds

# The lines exported together. Each export loads the faces of the cards its scenarios name
# from the card store, so a batch shares that cost.
BATCH = 256

# A page bounds the amount of generation lost on interruption. Limit total checkpoint
# bytes across trees even when builds change frequently and no listing reaches prune().
PAGE_CARDS = 256
PAGE_BYTES = 64 << 20

# How long a row no listing has used is kept. A tree that starts from a commit two weeks old
# relists from scratch.
KEEP_DAYS = 14

# How often a listing that waits for another's pages says so. Ignite ends a listing that is
# silent for 15 minutes.
WAIT_NOTICE_S = 60.0

# The data files the exporters read beside the scenario's line: each card's faces and Oracle
# text (`card_store.STORE`), and the tables `catalogs` and `set_groups` load. The store is read
# by name, so `Records` hashes its records for each line instead.
STORE = "data/card-store.tsv"
EXPORT_DATA: tuple[str, ...] = (
    "data/catalogs.json",
    "data/oracle-forge-card-bugs.json",
    "data/oracle-token-names.json",
    "data/oracle-xmage-card-bugs.json",
    "data/set-groups.json",
    "data/supplements.json",
)

# The modules whose code builds an export and is not among the family's `digest_inputs`.
EXPORT_MODULES: tuple[str, ...] = ("tools/src/vellum_tools/oracle_exports.py",)

# Exports `entries`, each at its place among its card's scenarios in `indices`, and gives
# each one's digest by label (`oracle.exported`).
Export = Callable[[list[dict[str, object]], list[int]], dict[str, str]]

# Runs the dump (`oracle.dump_lines`): the tree, the seeds of random scenarios, the first seed,
# the scenario labels and the cards to write.
Dump = Callable[
    [Path, int, int | None, Iterable[str] | None, Iterable[str] | None],
    Iterable[bytes],
]


def path() -> Path:
    return oracles.root() / "ignite" / "exports.sqlite"


def expanded(repo: Path, declared: Sequence[str]) -> list[str]:
    """`declared` with each pattern, such as `.../xmage*.py`, replaced by the files it
    matches, relative to `repo`."""
    return [
        name
        for p in declared
        for name in (
            (f.relative_to(repo).as_posix() for f in repo.glob(p)) if "*" in p else [p]
        )
    ]


def exporter_key(repo: Path, pins: Sequence[str]) -> str:
    """A hash of what every export reads besides its line (see the module's docstring)."""
    manifest = tomllib.loads((repo / "ignite" / "checks" / "oracle.toml").read_text())
    declared = cast(list[str], manifest["family"]["oracle"]["digest_inputs"])
    # The registry glob matches tens of thousands of files. None can be
    # Python exporters, and the scenario binary already covers their contents.
    patterns = [p for p in declared if not p.startswith("engine/")]
    modules = [
        p
        for p in expanded(repo, patterns)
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
    for pin in pins:
        digest.update(pin.encode() + b"\0")
    return digest.hexdigest()


def page_key(binary: Path, generated: int, exporter: str, repo: Path) -> str:
    """The binary embeds the card table, rules, scenarios and default first seed. Hash
    its contents across rebuilds, along with the dump arguments and listing format. A saved
    page holds export digests, so any change to the card store dumps the pages again, and
    `Records` then decides which of their lines to export."""
    with binary.open("rb") as file:
        digest = hashlib.file_digest(file, "sha256")
    digest.update(f"pages-v2:{generated}:{PAGE_CARDS}:{exporter}".encode())
    if (store := repo / STORE).is_file():
        with store.open("rb") as file:
            digest.update(hashlib.file_digest(file, "sha256").digest())
    return digest.hexdigest()


class Records:
    """A hash of what the exporters can read of the card store for one line: for each card
    the line names (`scenario_names.named_cards`), its record, the records of the tokens it
    makes and of the other cards it melds with, or for a name that is no card, the tokens of
    that name. Each name is read once a listing."""

    def __init__(self, store: card_store.Store | None) -> None:
        self.store = store
        self.names: dict[str, bytes] = {}

    def digest(self, entry: dict[str, object]) -> bytes:
        return self.digest_names(scenario_names.named_cards([entry]))

    def digest_names(self, names: Iterable[str]) -> bytes:
        if self.store is None:
            return b""
        return b"".join(map(self._name, names))

    def _name(self, name: str) -> bytes:
        if (found := self.names.get(name)) is None:
            store = cast(card_store.Store, self.store)
            record = store.card(name)
            if record is None:
                read: list[object] = [*store.tokens(name)]
            else:
                meld = cast(dict[str, str], record.get("meld", {}))
                partners = [store.card(n) for n in meld.values()]
                read = [record, *store.made_by(record), *partners]
            text = json.dumps([name, read], sort_keys=True)
            found = self.names[name] = hashlib.sha256(text.encode()).digest()
        return found


class Cache:
    """The rows of `exports.sqlite`: each line's digest by its two keys, and the day a listing
    last used it."""

    def __init__(
        self,
        file: Path,
        db: sqlite3.Connection,
        key: str,
        records: Records | None = None,
    ) -> None:
        self.file = file
        self.records: Records = records or Records(None)
        self.db = db
        self.key = key
        self.today = int(time.time()) // 86400
        self.listed = 0
        self.exported = 0
        self.pool: ProcessPoolExecutor | None = None

    @staticmethod
    @contextmanager
    def open(file: Path, key: str, repo: Path | None = None) -> Iterator[Cache]:
        """`repo` is the tree whose card store the lines are exported with."""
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
            db.execute(
                "CREATE TABLE IF NOT EXISTS pages (dump TEXT, start INTEGER, "
                "payload BLOB NOT NULL, PRIMARY KEY (dump, start))"
            )
            db.execute(
                "CREATE TABLE IF NOT EXISTS dumps "
                "(dump TEXT PRIMARY KEY, payload BLOB NOT NULL)"
            )
            db.commit()
            path = None if repo is None else repo / STORE
            store = (
                card_store.Store(path) if path is not None and path.is_file() else None
            )
            cache = Cache(file, db, key, Records(store))
            try:
                with card_store.cached_reads():
                    yield cache
            finally:
                if store is not None:
                    store.close()
                pool = cache.pool
                if pool is not None:
                    pool.shutdown()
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

    def page(self, key: str, start: int) -> tuple[list[Listed], bool] | None:
        row = self.db.execute(
            "SELECT payload FROM pages WHERE dump = ? AND start = ?", (key, start)
        ).fetchone()
        if row is None:
            return None
        more, items = json.loads(zlib.decompress(row[0]))
        self.listed += len(items)
        return [Listed(*item) for item in items], more

    def save_page(self, key: str, start: int, items: list[Listed], more: bool) -> None:
        rows = [(i.entry, i.entry_hash, i.index, i.export) for i in items]
        payload = zlib.compress(json.dumps([more, rows]).encode(), 1)
        if len(payload) > PAGE_BYTES:
            return
        with self.db:
            self.db.execute(
                "INSERT OR REPLACE INTO pages VALUES (?, ?, ?)", (key, start, payload)
            )
            self._bound("pages")

    def _bound(self, table: str) -> None:
        """Deletes the oldest rows of `table` past `PAGE_BYTES` of payload."""
        self.db.execute(
            f"DELETE FROM {table} WHERE rowid IN (SELECT rowid FROM "
            "(SELECT rowid, SUM(length(payload)) OVER (ORDER BY rowid DESC) AS total "
            f"FROM {table}) WHERE total > ?)",
            (PAGE_BYTES,),
        )

    def scoped_dump(
        self,
        binary: Path,
        repo: Path,
        generated: int,
        cards: Sequence[str] | None,
        dump: Dump,
    ) -> Iterator[bytes]:
        """The dump's lines for `cards`, or for every card when None, from what an earlier
        request saved where it can."""
        if cards is None:
            whole = page_key(binary, generated, self.key, repo)
            yield from self.saved_dump(
                json.dumps([whole, None]),
                lambda: dump(repo, generated, None, None, None),
            )
        else:
            build = page_key(binary, 0, self.key, repo)
            yield from self.card_dump(build, repo, generated, cards, dump)

    def card_dump(
        self,
        build: str,
        repo: Path,
        generated: int,
        cards: Sequence[str],
        dump: Dump,
    ) -> Iterator[bytes]:
        """The lines of a dump of `cards`, in the dump's order. Only the cards with nothing
        saved under `build` are dumped, together, and each is saved once that dump has
        finished without an error. `generated` seeds matter only to the random scenarios.
        """
        keys = {
            card: json.dumps(
                [build, card, generated if card == oracle_seeds.GENERATED else 0]
            )
            for card in cards
        }
        found: dict[str, list[bytes]] = {}
        missing: list[str] = []
        for card, key in keys.items():
            row = self.db.execute(
                "SELECT payload FROM dumps WHERE dump = ?", (key,)
            ).fetchone()
            if row is None:
                missing.append(card)
            else:
                found.update(by_card(gzip.decompress(row[0]).splitlines(True)))
        print(
            f"oracle: dumping {len(missing)} of {len(keys)} cards",
            file=sys.stderr,
            flush=True,
        )
        if missing:
            seeds = generated if oracle_seeds.GENERATED in missing else 0
            written = by_card(dump(repo, seeds, None, None, missing))
            rows: list[tuple[str, bytes]] = []
            for card in missing:
                lines = b"".join(
                    line
                    for name in sorted(written)
                    if names_card(card, name)
                    for line in written[name]
                )
                payload = gzip.compress(lines, 1)
                if len(payload) <= PAGE_BYTES:
                    rows.append((keys[card], payload))
            with self.db:
                self.db.executemany("INSERT OR REPLACE INTO dumps VALUES (?, ?)", rows)
                self._bound("dumps")
            found.update(written)
        for name in sorted(found):
            yield from found[name]

    def saved_dump(
        self, key: str, dump: Callable[[], Iterable[bytes]]
    ) -> Iterator[bytes]:
        """The lines saved under `key`, or else those of `dump`, saved once it has finished
        without an error if they compress to at most `PAGE_BYTES`."""
        row = self.db.execute(
            "SELECT payload FROM dumps WHERE dump = ?", (key,)
        ).fetchone()
        if row is not None:
            print("oracle: listing from the saved dump", file=sys.stderr, flush=True)
            with gzip.GzipFile(fileobj=io.BytesIO(row[0])) as lines:
                yield from lines
            return
        buffer = io.BytesIO()
        with gzip.GzipFile(fileobj=buffer, mode="wb", compresslevel=1) as packer:
            for line in dump():
                if buffer.tell() <= PAGE_BYTES:
                    packer.write(line)
                yield line
        if buffer.tell() <= PAGE_BYTES:
            with self.db:
                self.db.execute(
                    "INSERT OR REPLACE INTO dumps VALUES (?, ?)",
                    (key, buffer.getvalue()),
                )
                self._bound("dumps")

    def prune(self) -> None:
        self.db.execute("DELETE FROM exports WHERE used < ?", (self.today - KEEP_DAYS,))
        self.db.commit()


def names_card(asked: str, card: str) -> bool:
    """Whether `vellum_scenario dump --cards` writes `card` when asked for `asked`: either may
    be the front face of the other's full name (`Cards::matches` in the dump)."""
    front = " // "
    return (
        card in (asked, asked.partition(front)[0]) or card.partition(front)[0] == asked
    )


def by_card(lines: Iterable[bytes]) -> dict[str, list[bytes]]:
    """The dump's lines under the card each one names, in the order they came."""
    found: dict[str, list[bytes]] = {}
    for line in lines:
        if line.strip():
            card = str(cast(dict[str, object], json.loads(line))["card"])
            found.setdefault(card, []).append(line)
    return found


def named_dump(
    repo: Path,
    binary: Path,
    pins: Sequence[str],
    generated: int,
    cards: Iterable[str],
    dump: Dump,
) -> tuple[str, list[bytes]]:
    """The exporter key and dump lines shared by the listing and playback."""
    key = exporter_key(repo, pins)
    with Cache.open(path(), key) as cache:
        return key, list(
            cache.scoped_dump(binary, repo, generated, sorted(set(cards)), dump)
        )


@dataclass
class Listed:
    """One line of the dump: what the listing keeps of its scenario (`entry`), its
    `entry_hash`, its place among its card's scenarios, and its digest once known. `pending`
    holds the parsed scenario while it still needs to be exported."""

    entry: dict[str, object]
    entry_hash: str
    index: int
    export: str | None = None
    pending: dict[str, object] | None = None


def read(
    lines: Iterable[bytes],
    cache: Cache,
    keep: Callable[[dict[str, object]], dict[str, object]],
) -> Iterator[Listed]:
    """Yield dump lines in order, using cached digests where available. `keep` retains
    the card, scenario name and any other fields needed to list or select the check."""
    counters: dict[str, int] = {}
    unread: list[Listed] = []

    def look_up() -> Iterator[Listed]:
        hits = cache.get([item.entry_hash for item in unread])
        cache.listed += len(unread)
        for item in unread:
            if (hit := hits.get(item.entry_hash)) is not None:
                item.export, item.pending = hit, None
            yield item
        unread.clear()

    for raw in lines:
        line = raw.rstrip(b"\r\n")
        if not line:
            continue
        entry = cast(dict[str, object], json.loads(line))
        card = str(entry["card"])
        counters[card] = counters.get(card, 0) + 1
        index = counters[card]
        records = cache.records.digest(entry)
        entry_hash = hashlib.sha256(b"%d\n" % index + records + line).hexdigest()
        unread.append(Listed(keep(entry), entry_hash, index, pending=entry))
        if len(unread) >= BATCH:
            yield from look_up()
    yield from look_up()


def full(
    stream: Iterable[bytes],
    cache: Cache,
    keep: Callable[[dict[str, object]], dict[str, object]],
    export: Export,
) -> list[Listed]:
    """Export while reading so only a few batches retain parsed scenarios."""
    picked: list[Listed] = []

    def record() -> Iterator[Listed]:
        for item in read(stream, cache, keep):
            picked.append(item)
            yield item

    finish(record(), cache, export)
    return picked


def _commit_page(
    cache: Cache, key: str, page_start: int, items: list[Listed], more: bool
) -> None:
    cache.save_page(key, page_start, items, more)
    print(
        f"oracle: listed the cards from {page_start}, {len(items)} scenarios",
        file=sys.stderr,
        flush=True,
    )


def _stream_pages(
    key: str,
    start: int,
    source: Iterable[bytes],
    cache: Cache,
    keep: Callable[[dict[str, object]], dict[str, object]],
    export: Export,
    picked: list[Listed],
) -> int | None:
    """Read consecutive uncached pages from `source`, returning the next cached offset or
    `None` when the listing finished."""
    stream = iter(source)
    pending: tuple[int, list[Listed], bool] | None = None
    try:
        while True:
            first = next(stream, None)
            if first is None:
                raise ValueError(f"missing dump trailer at card {start}")
            if pending is not None:
                prev_start, prev_items, prev_more = pending
                _commit_page(cache, key, prev_start, prev_items, prev_more)
                pending = None
            page = Page()
            items = full(page.read_one(first, stream), cache, keep, export)
            if page.more is None:
                raise ValueError(f"missing dump trailer at card {start}")
            picked.extend(items)
            if not page.more:
                _commit_page(cache, key, start, items, False)
                return None
            next_start = start + PAGE_CARDS
            if cache.page(key, next_start) is not None:
                _commit_page(cache, key, start, items, True)
                return next_start
            pending = (start, items, True)
            start = next_start
    finally:
        close = getattr(source, "close", None)
        if callable(close):
            close()


def nightly(
    key: str,
    dump: Callable[[int], Iterable[bytes]],
    cache: Cache,
    keep: Callable[[dict[str, object]], dict[str, object]],
    export: Export,
    dump_pages: Callable[[int], Iterable[bytes]] | None = None,
) -> list[Listed]:
    """`_pages`, after any other listing of the same `key` has ended. Without the wait, two
    that start together both dump and export every card."""
    lock = cache.file.with_name(f"pages-{key[:16]}.lock")
    while True:
        try:
            with system.file_lock(lock, timeout=WAIT_NOTICE_S):
                return _pages(key, dump, cache, keep, export, dump_pages)
        except system.LockHeld:
            print(
                "oracle: waiting for another listing of the same cards",
                file=sys.stderr,
                flush=True,
            )


def _pages(
    key: str,
    dump: Callable[[int], Iterable[bytes]],
    cache: Cache,
    keep: Callable[[dict[str, object]], dict[str, object]],
    export: Export,
    dump_pages: Callable[[int], Iterable[bytes]] | None,
) -> list[Listed]:
    """Resume at a whole card so indices restart at one. Read through process exit
    before committing even a page with a valid trailer. When `dump_pages` is provided,
    streams consecutive uncached pages from one process and commits each page once the
    next page starts or the process exits cleanly. Each page dumped here prints a line,
    because Ignite kills a listing whose output stays silent for 15 minutes, and all the pages
    together can take longer than that on the one core a scheduled sweep gets."""
    picked: list[Listed] = []
    start = 0
    while True:
        saved = cache.page(key, start)
        if saved is not None:
            items, more = saved
            picked.extend(items)
            if not more:
                return picked
            start += PAGE_CARDS
            continue
        if dump_pages is not None:
            next_start = _stream_pages(
                key, start, dump_pages(start), cache, keep, export, picked
            )
            if next_start is None:
                return picked
            start = next_start
            continue
        page = Page()
        items = full(page.read(dump(start)), cache, keep, export)
        if page.more is None:
            raise ValueError(f"missing dump trailer at card {start}")
        _commit_page(cache, key, start, items, page.more)
        picked.extend(items)
        if not page.more:
            return picked
        start += PAGE_CARDS


@dataclass
class Page:
    more: bool | None = None

    def read(self, stream: Iterable[bytes]) -> Iterator[bytes]:
        lines = iter(stream)
        first = next(lines, None)
        if first is None:
            return
        yield from self.read_one(first, lines)
        if next(lines, None) is not None:
            raise ValueError("unexpected or truncated dump output")

    def read_one(self, first: bytes, stream: Iterator[bytes]) -> Iterator[bytes]:
        rows = 0
        line: bytes | None = first
        while line is not None:
            if not line.endswith(b"\n"):
                raise ValueError("unexpected or truncated dump output")
            if line.startswith(b"#"):
                if line not in (
                    f"# {rows} true\n".encode(),
                    f"# {rows} false\n".encode(),
                ):
                    raise ValueError("invalid dump trailer")
                self.more = line.endswith(b"true\n")
                if not self.more and next(stream, None) is not None:
                    raise ValueError("unexpected or truncated dump output")
                return
            if not line.strip():
                raise ValueError("empty dump line")
            rows += 1
            yield line
            line = next(stream, None)


# The most export processes one listing starts. `ProcessPoolExecutor` allows 61 on Windows.
MAX_WORKERS: int = min(os.cpu_count() or 1, 61)


def granted_cores() -> int:
    """Read the grant's file when available, with the initial grant as a fallback."""
    if cores_file := os.environ.get("IGNITE_CORES_FILE"):
        try:
            return max(1, int(Path(cores_file).read_text(encoding="utf-8")))
        except (OSError, ValueError):
            pass
    return max(1, int(os.environ.get("IGNITE_CORES") or os.cpu_count() or 1))


def finish(chosen: Iterable[Listed], cache: Cache, export: Export) -> None:
    """Export misses in batches. The listing process commits the results in batch order. The
    grant is read again for each batch, so a listing that starts on one core uses the cores
    Ignite adds while it runs."""

    def arguments(part: Sequence[Listed]) -> tuple[list[dict[str, object]], list[int]]:
        return [cast(dict[str, object], item.pending) for item in part], [
            item.index for item in part
        ]

    def save(part: Sequence[Listed], keys: dict[str, str]) -> None:
        for item in part:
            item.export, item.pending = keys[oracle_exports.label(item.entry)], None
        cache.put((item.entry_hash, cast(str, item.export)) for item in part)
        cache.exported += len(part)

    def parts() -> Iterator[tuple[Listed, ...]]:
        # The exporter returns one value per label. Separate repeated labels so
        # each cached digest belongs to its own line and index, even on partial hits.
        part: list[Listed] = []
        labels: set[str] = set()
        for item in chosen:
            if item.pending is None:
                continue
            label = oracle_exports.label(item.entry)
            if label in labels:
                yield tuple(part)
                part.clear()
                labels.clear()
            labels.add(label)
            part.append(item)
            if len(part) == BATCH:
                yield tuple(part)
                part.clear()
                labels.clear()
        if part:
            yield tuple(part)

    batches = parts()
    part = next(batches, ())
    pending: deque[tuple[tuple[Listed, ...], Future[dict[str, str]]]] = deque()
    while part:
        workers = min(granted_cores(), MAX_WORKERS)
        # One core, or a single batch, is not worth a worker process.
        following = next(batches, ()) if workers > 1 or pending else None
        if not pending and not following:
            save(part, export(*arguments(part)))
            part = next(batches, ()) if following is None else following
            continue
        if cache.pool is None:
            # Spawn without inheriting the listing's SQLite connection or the dump's open pipe.
            # The pool starts a process only when a batch finds none idle.
            cache.pool = ProcessPoolExecutor(
                MAX_WORKERS,
                mp_context=get_context("spawn"),
                initializer=card_store.start_read_cache,
            )
        pending.append((part, cache.pool.submit(export, *arguments(part))))
        # Bound the parsed dump held by an eager listing, even on a completely cold cache.
        while len(pending) >= workers:
            ready, result = pending.popleft()
            save(ready, result.result())
        part = following or ()
    for ready, result in pending:
        save(ready, result.result())
