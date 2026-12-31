"""Reads The client's recordings pack, the file `record` builds and `client` plays, without `client`.

The pack is `Contents` in client/crates/vellum_inspect/src/pack/mod.rs, written by
postcard: its format `VERSION`, then the entries sorted by name and seat. Each entry is its name,
its seat's index, its number of views and either its messages as a JSON array compressed with
raw deflate or why it could not be recorded. Postcard writes every unsigned integer wider than a
byte as a LEB128 varint, a byte string as its length and then its bytes, and an enum as its
variant's index.
"""

from __future__ import annotations

import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import zlib
from collections import deque
from collections.abc import Callable, Iterable, Iterator
from contextlib import contextmanager
from dataclasses import dataclass
from mmap import ACCESS_READ, mmap
from pathlib import Path

from . import paths

# The pack format this reader knows, `vellum_inspect::pack::VERSION`.
VERSION = 3
PACK_ENV = "VELLUM_CLIENT_PACK"
MANIFEST_ENV = "VELLUM_CLIENT_MANIFEST"
# The recorder's switches for part of the corpus or its static manifest
# (`vellum_inspect::full_pack::{GROUPS, RECORDINGS, MANIFEST}`).
GROUPS = "--groups"
RECORDINGS = "--recordings"
MANIFEST = "--manifest"
# The lines of the recorder's stderr that a failed recording keeps.
_SAID_LINES = 40


def record(binary: Path, *selection: str) -> Path:
    """Build the selected pack and read the path the recorder prints. Before it, evicts old
    cache entries (`cache_prune`), at most once an hour.

    The recorder's stderr is passed through as it arrives. When the recorder fails, the error
    keeps its last lines, which say why."""
    _prune()
    with subprocess.Popen(
        [str(binary), *selection],
        cwd=paths.WORKSPACE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        encoding="utf-8",
        errors="replace",
    ) as child:
        stdout, stderr = child.stdout, child.stderr
        assert stdout is not None
        assert stderr is not None
        said: deque[str] = deque(maxlen=_SAID_LINES)
        for line in stderr:
            said.append(line)
            sys.stderr.write(line)
            sys.stderr.flush()
        # The recorder prints one path, which fits in the pipe while stderr is read.
        printed = stdout.read()
    if child.returncode:
        raise subprocess.CalledProcessError(
            child.returncode, child.args, stderr="".join(said)
        )
    return Path(printed.strip().splitlines()[-1])


def manifest(
    binary: Path, *, verify: bool = False, stop_on_missing: bool = False
) -> str:
    """Read the declared entries or discover the current card moments when verifying.

    With `stop_on_missing`, verifying may stop once a corpus line certainly names no
    recording. The listing then lacks only missing names, but holds unverified ones."""
    switches = ["--verify"] if verify else []
    if stop_on_missing:
        switches.append("--stop-on-missing")
    return _manifest(binary, *switches)


def interface_manifest(binary: Path) -> str:
    """List interface recordings, discovering only the groups with generated moments."""
    return _manifest(binary, "--interface")


def _manifest(binary: Path, *switches: str) -> str:
    done = subprocess.run(
        [str(binary), MANIFEST, *switches],
        cwd=paths.WORKSPACE,
        stdout=subprocess.PIPE,
        encoding="utf-8",
        check=False,
    )
    if done.returncode:
        raise subprocess.CalledProcessError(done.returncode, done.args)
    return done.stdout


def manifest_entries(text: str) -> set[tuple[str, int]]:
    """Read the recording name and seat from each row of the recorder's manifest."""
    entries: set[tuple[str, int]] = set()
    for line, row in enumerate(text.splitlines(), 1):
        name, *fields = row.split("\t")
        if (
            not name
            or len(fields) != 2
            or not all(field.isdecimal() for field in fields)
        ):
            raise ValueError(
                f"recording manifest line {line}: expected name, seat and player count"
            )
        entry = (name, int(fields[0]))
        if entry in entries:
            raise ValueError(f"recording manifest line {line}: duplicate {entry!r}")
        entries.add(entry)
    return entries


def _prune() -> None:
    """Evict old cache entries. This is housekeeping: whatever it does, and also when it fails,
    the recorder that runs next builds a pack that is missing. So the checks that play a pack
    do not have `cache_prune` among their inputs, and it is imported here, where a fault in it
    cannot end them."""
    try:
        from .. import cache_prune

        cache_prune.prune_hourly()
    except Exception as error:
        print(f"the cache was not pruned: {error!r}", file=sys.stderr)


@contextmanager
def using(pack_file: Path) -> Iterator[None]:
    """Have the inspector play `pack_file` instead of the full pack until the block ends."""
    before = os.environ.get(PACK_ENV)
    os.environ[PACK_ENV] = str(pack_file)
    try:
        yield
    finally:
        if before is None:
            del os.environ[PACK_ENV]
        else:
            os.environ[PACK_ENV] = before


@contextmanager
def using_manifest(manifest_file: Path) -> Iterator[None]:
    """Have the inspector list tests from `manifest_file` instead of opening a pack."""
    before = os.environ.get(MANIFEST_ENV)
    os.environ[MANIFEST_ENV] = str(manifest_file)
    try:
        yield
    finally:
        if before is None:
            del os.environ[MANIFEST_ENV]
        else:
            os.environ[MANIFEST_ENV] = before


@contextmanager
def pinned(find: Callable[[], Path]) -> Iterator[Path]:
    """A private name for the pack that `find` returns, kept until the block ends. A test run
    opens the pack many times, and meanwhile another worktree can prune it from the shared
    cache."""
    with tempfile.TemporaryDirectory(prefix="vellum-recordings-") as directory:
        dest = Path(directory) / "recordings.bin"
        try:
            _pin(find(), dest)
        except FileNotFoundError:
            # The cache evicted the pack between the recorder returning and our open.
            _pin(find(), dest)
        yield dest


def _pin(source: Path, dest: Path) -> None:
    try:
        os.link(source, dest)
    except FileNotFoundError:
        raise
    except OSError:
        # The cache and the temporary directory can be on different volumes.
        shutil.copyfile(source, dest)


@dataclass(frozen=True)
class Entry:
    """One recording: its name, the seat it is seen from, and its messages compressed (`None`
    when it could not be recorded)."""

    name: str
    seat: int
    deflated: bytes | None
    why: str = ""

    def messages(self) -> str:
        """The recording's messages, a JSON array, or `""` when it could not be recorded."""
        if self.deflated is None:
            return ""
        # Raw deflate, with no zlib header: `miniz_oxide::deflate::compress_to_vec`.
        return zlib.decompress(self.deflated, -15).decode("utf-8", errors="replace")


class Reader:
    def __init__(self, data: bytes | mmap) -> None:
        self.data = data
        self.at = 0

    def varint(self) -> int:
        value = 0
        shift = 0
        while True:
            byte = self.data[self.at]
            self.at += 1
            value |= (byte & 0x7F) << shift
            if byte < 0x80:
                return value
            shift += 7

    def byte(self) -> int:
        self.at += 1
        return self.data[self.at - 1]

    def bytes(self, *, copy: bool = True) -> bytes:
        length = self.varint()
        if self.at + length > len(self.data):
            raise IndexError("a byte string runs past the end")
        self.at += length
        return self.data[self.at - length : self.at] if copy else b""


def read(
    data: bytes | mmap, select: Callable[[str, int], bool] | None = None
) -> list[Entry]:
    """The entries of a pack's bytes. Raises `ValueError` when they are not a pack of
    [`VERSION`]."""
    reader = Reader(data)
    try:
        version = reader.varint()
        if version != VERSION:
            raise ValueError(f"a pack of version {version}, not {VERSION}")
        entries: list[Entry] = []
        for _ in range(reader.varint()):
            name = reader.bytes().decode("utf-8")
            seat = reader.byte()
            reader.varint()  # views
            made = reader.varint() == 0
            wanted = select is None or select(name, seat)
            body = reader.bytes(copy=wanted)
            if not wanted:
                continue
            if made:
                entries.append(Entry(name, seat, body))
            else:
                why = body.decode("utf-8", errors="replace")
                entries.append(Entry(name, seat, None, why))
    except IndexError as error:
        raise ValueError("not a pack: it ends inside an entry") from error
    if reader.at != len(data):
        raise ValueError("not a pack: bytes follow its last entry")
    return entries


def read_file(
    path: Path, select: Callable[[str, int], bool] | None = None
) -> list[Entry]:
    """Read selected entries, checking the whole pack's framing and copying only selected
    compressed messages. The recorder publishes packs by replacing the file."""
    with path.open("rb") as file:
        if not os.fstat(file.fileno()).st_size:
            return read(b"", select)
        with mmap(file.fileno(), 0, access=ACCESS_READ) as contents:
            return read(contents, select)


def names_in(text: str, names: Iterable[str]) -> set[str]:
    """The `names` that a JSON string of `text` spells exactly.

    A card's name holds no quote, so a JSON string that is a name is a piece of the text between
    two quotes, and splitting the text at every quote finds it. At worst the split also finds a
    name that follows an escaped quote, which only adds an input. Over the 260 MB of JSON the
    recordings hold, the split takes 3 s where matching every JSON string with a regular
    expression took 12 s."""
    spellings = names if isinstance(names, set) else set(names)
    return spellings.intersection(text.split('"'))


def deck_cards(text: str, by_module: dict[str, str]) -> set[str]:
    """The card files of the cards a decklist names, as `4 Counterspell`."""
    # Imported here because the Windows builds read a pack and never a deck.
    from .. import set_groups

    found: set[str] = set()
    for line in text.splitlines():
        match = re.match(r"^\s*\d+\s+(.+?)\s*$", line)
        if match:
            module = set_groups.card_module(match.group(1))
            if module in by_module:
                found.add(by_module[module])
    return found


def fixture_decks(
    defined: list[dict[str, object]], decks: dict[str, str], files: Iterable[str]
) -> dict[str, set[str]]:
    """The card files each fixture's decks hold, by fixture, for the fixtures that play from a
    deck: `decks` (agents' games, a `TEST_DECKS` key or `fuzz:<seed>`). `decks` maps a deck's name (a `TEST_DECKS` key or a file under docs/sample-decks) to
    its list. An agent's choices depend on the cards it cannot see, which no view names, so its
    whole deck is read. A fuzz deck may hold any card, so it reads every card file."""
    files = list(files)
    by_module = {Path(f).stem: f for f in files}
    found: dict[str, set[str]] = {}
    for fixture in defined:
        names: list[str] = []
        listed_decks = fixture.get("decks")
        if isinstance(listed_decks, list):
            names += [str(d) for d in listed_decks]
        cards: set[str] = set()
        for name in names:
            if name.startswith("fuzz:"):
                cards |= set(files)
            elif name in decks:
                cards |= deck_cards(decks[name], by_module)
        if cards:
            found[str(fixture["name"])] = cards
    return found


# The card names each recording's messages spell, kept across packs in The client's cache by a
# digest of the recording's compressed messages and of every card name. An edit to a card file
# names a new pack, but the edit changes only the recordings that play that card, so only those
# are read again.
SEEN_KEPT = "ignite-cards-seen.json"
# The most recordings [`SEEN_KEPT`] holds before it is cut to the present pack's.
SEEN_MOST = 20_000


def names_seen(
    entries: list[Entry], names: Iterable[str], keep: bool = True
) -> dict[str, set[str]]:
    """[`names_in`] of each recording's messages from both seats, by recording, reusing what
    [`SEEN_KEPT`] holds for a recording whose messages and card names it has seen before.
    Without `keep`, which suits a pack of a few recordings, it leaves that file as it is.
    """
    ordered = sorted(names)
    known = hashlib.blake2b("\n".join(ordered).encode()).digest()
    spellings = set(ordered)
    kept_file = paths.cache() / SEEN_KEPT
    try:
        kept: dict[str, list[str]] = json.loads(kept_file.read_text())
    except (OSError, ValueError):
        kept = {}
    present: dict[str, list[str]] = {}
    seen: dict[str, set[str]] = {}
    for entry in entries:
        spelled = seen.setdefault(entry.name, set())
        if entry.deflated is None:
            continue
        key = hashlib.blake2b(entry.deflated, key=known[:64]).hexdigest()
        if key not in kept:
            kept[key] = sorted(names_in(entry.messages(), spellings))
        present[key] = kept[key]
        spelled |= set(kept[key])
    if not keep:
        return seen
    if len(kept) > SEEN_MOST:
        kept = present
    partial = kept_file.with_name(f"{kept_file.name}.{os.getpid()}.tmp")
    partial.write_text(json.dumps(kept))
    os.replace(partial, kept_file)
    return seen


# Spec moments are derived by playing the card scenarios, so the corpus check
# reads the verified manifest's index.
CORPUS_INPUTS: list[str] = [
    "engine/cards/**",
    "engine/crates/**",
    "client/crates/vellum_record/**",
    "data/client/conventions/**",
    "data/client/corpus.txt",
    "Cargo.lock",
    "data/card-store.tsv",
    "data/set-groups.json",
    paths.FIXTURE_DEFINITIONS,
    "docs/sample-decks/**",
]


def corpus_error(line: int, name: str) -> str:
    """The message for the corpus line `line` (counted from 1) naming no recording."""
    return f"data/client/corpus.txt:{line}: no recording named {name!r}"


def stale_corpus_error(line: int, name: str) -> str:
    """[`corpus_error`] with how to correct the line. Updating one card takes seconds, and
    updating the whole corpus records every card, which takes most of an hour."""
    card, slash, _ = name.partition("/")
    remedy = (
        f"run `just client corpus --update {card}/`, which records only that card"
        if slash
        else "delete the line"
    )
    return f"{corpus_error(line, name)}; {remedy}"


def generated_name(name: str) -> bool:
    """Whether `name` is a generated scenario's recording, `<card>/generated-<number>...`. Its
    number and words change with the card's scenarios, so when no recording has it any more the
    card's current generated recordings stand in (`vellum_inspect::corpus::stand_ins`) and no
    validator fails."""
    return re.match(r"[^/]+/generated-[0-9]", name) is not None


def corpus_errors(text: str, names: set[str]) -> list[str]:
    """Reject any line that does not name a current recording, other than a
    stale generated name."""
    return [
        stale_corpus_error(line, name)
        for line, name in enumerate(text.splitlines(), 1)
        if name not in names and not generated_name(name)
    ]


def check_recordings(current: Path, expected: set[tuple[str, int]]) -> list[str]:
    """Compare the full pack with the verified manifest and report failed recordings."""
    entries = read(current.read_bytes())
    actual = {(entry.name, entry.seat) for entry in entries}
    return [
        *(
            f"No recording in pack: {name!r}, seat {seat}"
            for name, seat in sorted(expected - actual)
        ),
        *(
            f"Unexpected recording in pack: {name!r}, seat {seat}"
            for name, seat in sorted(actual - expected)
        ),
        *(
            f"Failed recording: {entry.name!r}, seat {entry.seat}"
            for entry in entries
            if entry.deflated is None
        ),
    ]


# The valued options may precede the recording in the native CLI.
RECORDING_OPTIONS = {
    "--seat",
    "--layout",
    "--profile",
    "--size",
    "--scale",
    "--tier",
    "--background",
    "--locale",
    "--font-scale",
    "--at",
    "--do",
    "--from",
    "--to",
    "--within",
    "--role",
    "--crop",
    "--region",
    "--beside",
    "--frames",
    "--every",
    "--rate",
    "--frame-width",
    "--stop-after",
    "--only",
    "--tests-file",
}


def _test_recording(name: str) -> str:
    """Remove the seat, window, locale and font scale from an interface test name."""
    name = re.sub(r"/@(?:115|130|150)$", "", name.removeprefix("client:"))
    name = re.sub(r"/(?:doubled|japanese)$", "", name)
    return name.rsplit("/", 2)[0] if name.count("/") >= 2 else name


def _tests_file_pack_selection(tests_file: str) -> tuple[str, ...]:
    """The minimal recorder selection for `--tests-file`, or `()` for the default corpus."""
    if tests_file == "-":
        return ()
    file_path = Path(tests_file)
    if not file_path.is_file():
        return ()
    recordings = {
        _test_recording(line)
        for raw in file_path.read_text(encoding="utf-8", errors="replace").splitlines()
        if (line := raw.strip())
    }
    if not recordings:
        return ()
    if len(recordings) == 1:
        return ("--prefix", f"{next(iter(recordings))}/")
    if all("/" in rec and not rec.startswith("story/") for rec in recordings):
        slugs = {rec.split("/", 1)[0] for rec in recordings}
        if len(slugs) == 1:
            return ("--prefix", f"{next(iter(slugs))}/")
    corpus_names = set((paths.DATA / "corpus.txt").read_text().splitlines())
    if any(
        "/" in rec and not rec.startswith("story/") and rec not in corpus_names
        for rec in recordings
    ):
        return ("--all",)
    return ()


def pack_selection(arguments: list[str]) -> tuple[str, ...]:
    """The recorder arguments for an explicit local request, or the default corpus."""
    if not arguments or "--help" in arguments or "-h" in arguments:
        return ()
    command, *args = arguments
    if (
        command == "test"
        and "--all" in args
        or command == "timeline"
        and "--all" in args
    ):
        return ("--all",)
    if command == "corpus":
        if "--snapshot" in args or "--against" in args:
            return ()
        prefixes = [arg for arg in args if not arg.startswith("--")]
        return ("--prefix", prefixes[0]) if len(prefixes) == 1 else ("--all",)
    positionals: list[str] = []
    only = ""
    tests_file = ""
    remaining = iter(args)
    for arg in remaining:
        flag, eq, value = arg.partition("=")
        if flag in RECORDING_OPTIONS:
            value = value if eq else next(remaining, "")
            if flag == "--only":
                only = value
            elif flag == "--tests-file":
                tests_file = value
        elif not arg.startswith("--"):
            positionals.append(arg)
    if command == "export" and not only:
        return ("--all",)
    name = only if command == "export" else next(iter(positionals), "")
    if command == "list":
        return ("--prefix", name) if name else ("--all",)
    if command == "describe":
        # Several cards are picked by `corpus.card_selection`; a value here is written
        # `--flag=value`, so every other word is a card.
        return ("--prefix", f"{name}/") if len(positionals) == 1 else ("--all",)
    if command == "test":
        if tests_file:
            return _tests_file_pack_selection(tests_file)
        if name:
            return ("--prefix", name)
    if command in {
        "info",
        "tree",
        "explain",
        "diff",
        "check",
        "timeline",
        "png",
        "film",
        "moment",
        "export",
    }:
        if name.startswith("client:"):
            name = _test_recording(name)
        # A story file or a fixture file, such as a bug report's `fixture.json`, holds its
        # own messages and needs no recording from the pack.
        if Path(name).suffix.lower() in {".story", ".json"}:
            return ()
        if not name or name.startswith("story/"):
            return ()
        if command in {"check", "film"}:
            return ("--prefix", f"{name}/")
        if "/" in name:
            names = (paths.DATA / "corpus.txt").read_text().splitlines()
            if name not in names:
                return ("--prefix", f"{name}/")
    return ()
