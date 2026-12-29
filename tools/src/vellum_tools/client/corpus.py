"""Record and check card spec moments one set crate at a time.

A card file that `just card ingest` wrote and nobody has read (a draft, `card_ingest.marker`) has
its recordings checked once, by ingest's `ui` step, and never named in `data/client/corpus.txt`:
at about six recordings a card, adding every draft's would multiply what each rerun of the
interface checks costs. So `--update` leaves drafts' recordings out, a sweep does not report them
as missing, and each part sweeps only one draft in eight (`sampled`). Any other card whose
`// Provisional` line says `ui` or `sampled` is treated as a draft here
(`provisional.outside_corpus`).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from collections.abc import Callable, Iterable
from contextlib import AbstractContextManager, ExitStack, nullcontext
from dataclasses import asdict, dataclass
from itertools import groupby
from pathlib import Path

from .. import card_files, paths, progress, provisional, system
from ..ignite.script import slug
from . import pack
from . import paths as client_paths

CRATES: Path = paths.ENGINE / "cards"
UPDATE = "just client corpus --update"
UNRECORDED = "data/unrecorded-cards.json"
# These inputs affect every part, along with every card crate under `engine/cards`: each part is
# checked against a baseline pack recorded from the whole catalog, so a card in one crate can
# change the verdict of another crate's part.
SHARED = (
    "client",
    "engine/crates",
    "Cargo.toml",
    "Cargo.lock",
    "data/client",
    "data/card-store.tsv",
    "data/set-groups.json",
    "data/design-tokens.json",
    "data/catalogs.json",
    "data/words",
    "data/save-breaks.json",
    "data/ui-conventions.json",
    "docs/sample-decks",
    "tools/src/vellum_tools/client/corpus.py",
    "tools/src/vellum_tools/client/pack.py",
    "tools/src/vellum_tools/card_files.py",
    "tools/src/vellum_tools/card_ingest/marker.py",
    "tools/src/vellum_tools/provisional.py",
    "tools/src/vellum_tools/ignite/script.py",
)
# A part sweeps one draft in this many (`sampled`).
DRAFT_SAMPLE = 8
# Amortize recorder and inspector startup across roughly a hundred recordings.
_SWEEP_CHUNK = 16


@dataclass(frozen=True)
class Part:
    crate: str
    digest: str
    cards: tuple[str, ...] | None = None


@dataclass(frozen=True)
class Sweep:
    missing: list[str]
    faults: list[str]
    tests: int
    # A full inspector replay counts names once across seats. Older results omit the count.
    recordings: int | None = None

    def _prefixes(self) -> str:
        """What an update names to record the missing recordings: their cards and fixtures."""
        found = sorted(
            {f"{recorded_card(m)}/" if "/" in m else m for m in self.missing}
        )
        return " ".join(found[:20])

    def message(self) -> str:
        lines: list[str] = []
        if self.missing:
            lines.extend(
                [
                    f"{len(self.missing)} recording(s) have signatures missing from the corpus:",
                    *self.missing[:20],
                    f"Run `{UPDATE} {self._prefixes()}` to add representatives.",
                ]
            )
        if self.faults:
            lines.append(f"{len(self.faults)} interface or recording failure(s):")
            lines.extend(self.faults[:20])
        return "\n".join(lines)


def sampled(part: Part, name: str) -> bool:
    """Whether `part` sweeps the draft `name`. A part's digest changes with any shared input, so
    each change sweeps a different eighth of the drafts, and the choice needs no clock.
    """
    key = f"{part.digest}\0{name}".encode()
    return int(hashlib.sha256(key).hexdigest(), 16) % DRAFT_SAMPLE == 0


def recorded_card(recording: str) -> str:
    """The card slug a recording's name starts with (`island` for `island/play`)."""
    return recording.split("/", 1)[0]


def without_drafts(result: Sweep, drafted: set[str]) -> Sweep:
    """`result` without the missing signatures of drafts' recordings, which the corpus never
    names. Their faults stay: a fault in a sampled draft fails the part."""
    return Sweep(
        missing=[m for m in result.missing if recorded_card(m) not in drafted],
        faults=result.faults,
        tests=result.tests,
        recordings=result.recordings,
    )


def left_out() -> set[str]:
    """The slugs of the cards whose recordings the corpus never names: the drafts nobody has
    read, and the provisional cards that keep theirs out."""
    return {
        slug(name)
        for name, path in card_files.implemented().items()
        if provisional.outside_corpus(path)
    }


def update_arguments(arguments: list[str], scratch: Path) -> list[str]:
    """`arguments` of `just client corpus`, with `--without` naming a file in `scratch` of the
    drafts' slugs when they ask for `--update`, so the corpus names no draft's recording.
    """
    if "--update" not in arguments:
        return arguments
    listed = scratch / "drafts.txt"
    listed.write_text(
        "".join(f"{each}\n" for each in sorted(left_out())),
        encoding="utf-8",
    )
    return [*arguments, f"--without={listed}"]


def crates() -> list[str]:
    return sorted(path.parent.name for path in CRATES.glob("*/Cargo.toml"))


def digest_files(digest: str, files: Iterable[str]) -> str:
    result = hashlib.sha256(digest.encode())
    for name in files:
        path = paths.REPO / name
        result.update(os.fsencode(name) + b"\0")
        if path.is_file():
            result.update(hashlib.sha256(path.read_bytes()).digest())
        result.update(b"\0")
    return result.hexdigest()


# Crates and host directories that neither `vellum_inspect` nor `vellum_record` links, so edits
# under them cannot change recording packs, signatures, or interface sweep results.
_EXCLUDED_CLIENT_DIRS: frozenset[str] = frozenset(
    {
        "android",
        "ios",
        "macos",
        "windows",
    }
)
_EXCLUDED_CLIENT_CRATES: frozenset[str] = frozenset(
    {
        "vellum_app",
        "vellum_assets",
        "vellum_client",
        "vellum_desktop",
        "vellum_host",
        "vellum_pictures",
        "vellum_render",
        "vellum_setup",
        "vellum_telemetry",
        "vellum_update",
    }
)
_EXCLUDED_ENGINE_CRATES: frozenset[str] = frozenset(
    {
        "vellum_art",
        "vellum_bench",
        "vellum_cli_main",
        "vellum_exhaust",
        "vellum_shell",
        "vellum_test_files",
        "vellum_workspace_hack",
    }
)


def _affects_corpus(name: str) -> bool:
    """Whether a tracked file under `SHARED` or `engine/cards` can affect corpus sweep output."""
    if name.endswith(".md"):
        return False
    segments = name.split("/")
    if any(seg in ("tests", "benches", "examples") for seg in segments):
        return False
    if len(segments) >= 2 and segments[0] == "client":
        if segments[1] in _EXCLUDED_CLIENT_DIRS:
            return False
        if (
            len(segments) >= 3
            and segments[1] == "crates"
            and segments[2] in _EXCLUDED_CLIENT_CRATES
        ):
            return False
    if (
        len(segments) >= 3
        and segments[0] == "engine"
        and segments[1] == "crates"
        and segments[2] in _EXCLUDED_ENGINE_CRATES
    ):
        return False
    return True


def parts(wanted: Iterable[str]) -> list[Part]:
    """One digest per crate, shared by manual sweep checkpoints and Ignite's `next`.

    A part records its own crate's cards and checks them against a baseline pack recorded from
    every crate, so its digest covers every card crate, the shared inputs and its crate's name.
    Editing a card in any crate therefore invalidates every part, and the same inputs give the
    same digests, so a resumed sweep reuses the parts it completed."""
    names = sorted(set(wanted))
    if not names:
        return []
    unknown = set(names) - set(crates())
    if unknown:
        raise ValueError(f"unknown card crate(s): {', '.join(sorted(unknown))}")
    raw = subprocess.check_output(
        [
            "git",
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--",
            *SHARED,
            "engine/cards",
        ],
        cwd=paths.REPO,
    )
    files = sorted(
        {
            name
            for raw_name in raw.split(b"\0")
            if raw_name and _affects_corpus(name := os.fsdecode(raw_name))
        }
    )
    baseline = digest_files("", files)
    return [
        Part(name, hashlib.sha256(f"{baseline}\0{name}".encode()).hexdigest())
        for name in names
    ]


def inspect(
    inspector: Path, selected: Path, *arguments: str
) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [str(inspector), "corpus", *arguments],
        env={**os.environ, pack.PACK_ENV: str(selected)},
        cwd=paths.REPO,
        capture_output=True,
        encoding="utf-8",
        check=False,
    )


def output(done: subprocess.CompletedProcess[str], codes: tuple[int, ...]) -> str:
    if done.returncode not in codes:
        raise ValueError(
            done.stderr.strip() or f"client corpus exited {done.returncode}"
        )
    return done.stdout


def _snapshot_input_stamp(inputs: tuple[Path, ...]) -> str | None:
    # Unix ctime changes on a same-size rewrite even when the writer restores mtime.
    # Windows stat does not expose change time, so always hash the contents there.
    if os.name == "nt":
        return None
    entries: list[tuple[str, tuple[int, ...] | None]] = []
    for path in inputs:
        try:
            info = path.stat()
        except FileNotFoundError:
            entries.append((path.name, None))
            continue
        except OSError:
            return None
        entries.append(
            (
                path.name,
                (
                    info.st_dev,
                    info.st_ino,
                    info.st_size,
                    info.st_mtime_ns,
                    info.st_ctime_ns,
                ),
            )
        )
    return hashlib.sha256(repr(entries).encode()).hexdigest()


def _snapshot_cache_path(corpus_pack: Path, inspector: Path) -> Path:
    """Reuse the baseline content digest while its pack and measurement inputs are unchanged."""
    cache = client_paths.cache()
    # Measure::new reads the window profiles and badge sizes from the checkout.
    data = Path(os.environ.get("VELLUM_CLIENT_DATA", client_paths.DATA))
    inputs = (
        corpus_pack,
        inspector,
        data / "badges.json",
        *sorted(data.glob("profiles/*.json")),
    )
    stamp = _snapshot_input_stamp(inputs)
    memo = cache / "corpus-signature-inputs-v1.txt"
    if stamp is not None:
        try:
            saved_stamp, saved_digest = memo.read_text(encoding="ascii").split()
            if saved_stamp == stamp and re.fullmatch(r"[0-9a-f]{24}", saved_digest):
                return cache / f"corpus-signatures-{saved_digest}.bin"
        except (OSError, ValueError):
            pass

    # The key still describes the bytes, so touching a pack to keep it in the cache
    # can require a rehash but does not force the inspector to rebuild the snapshot.
    digest = hashlib.sha256()
    for path in inputs:
        digest.update(os.fsencode(path.name) + b"\0")
        if path.is_file():
            with path.open("rb") as handle:
                digest.update(hashlib.file_digest(handle, "sha256").digest())
        digest.update(b"\0")
    content = digest.hexdigest()[:24]
    if stamp is not None and stamp == _snapshot_input_stamp(inputs):
        try:
            _save(memo, f"{stamp} {content}\n")
        except OSError:
            pass
    return cache / f"corpus-signatures-{content}.bin"


def _persist_snapshot(source: Path, destination: Path) -> None:
    """Atomically store a freshly built baseline snapshot in the cache directory."""
    destination.parent.mkdir(parents=True, exist_ok=True)
    fd, temp_name = tempfile.mkstemp(
        prefix=f".{destination.name}.", dir=destination.parent
    )
    os.close(fd)
    temp_path = Path(temp_name)
    try:
        shutil.copyfile(source, temp_path)
        os.replace(temp_path, destination)
    except PermissionError:
        temp_path.unlink(missing_ok=True)
        if not (system.WINDOWS and destination.is_file()):
            raise
    except BaseException:
        temp_path.unlink(missing_ok=True)
        raise


Measure = Callable[[str], AbstractContextManager[object, bool | None]]


def baseline(
    inspector: Path,
    recorder: Path,
    temp: Path,
    *,
    keep_local: bool = False,
    measure: Measure = nullcontext,
) -> Path:
    """The signatures of the recordings `data/client/corpus.txt` names, recorded once and kept in
    the cache by pack and inspector. With `keep_local`, keep a copy in the caller's scratch
    directory so cache pruning cannot remove it during verification."""
    try:
        return _baseline(inspector, recorder, temp, keep_local, measure)
    except FileNotFoundError:
        if not keep_local:
            raise
        # Pruning can evict the shared snapshot before the copy opens it. Record the clean
        # pack again, since the same prune can evict it too.
        return _baseline(inspector, recorder, temp, keep_local, measure)


def _baseline(
    inspector: Path, recorder: Path, temp: Path, keep_local: bool, measure: Measure
) -> Path:
    with measure("record"):
        corpus_pack = pack.record(recorder)
        cached = _snapshot_cache_path(corpus_pack, inspector)
    # The copy keeps the shared name, which a sweep's checkpoints use to identify the baseline.
    local = temp / "baseline" / cached.name
    local.parent.mkdir(exist_ok=True)
    # Several gate batches can get the same newly recorded pack at once. Only the first
    # needs to measure it. Check for its result after acquiring the lock.
    with ExitStack() as locks:
        with measure("corpus_lock_wait"):
            locks.enter_context(system.file_lock(cached.with_suffix(".lock")))
        if cached.is_file():
            if keep_local:
                with measure("corpus_copy"):
                    shutil.copyfile(cached, local)
            progress.say("baseline snapshot reused")
            return local if keep_local else cached
        with measure("signatures"):
            output(inspect(inspector, corpus_pack, "--snapshot", str(local)), (0,))
        with measure("corpus_publish"):
            _persist_snapshot(local, cached)
        progress.say("baseline snapshot recorded")
    return local if keep_local else cached


@dataclass(frozen=True)
class Cards:
    """The implemented cards by crate: those an agent wrote or read (audited), and those whose
    recordings the corpus leaves out (`left_out`), with the latter's slugs."""

    audited: dict[str, list[str]]
    drafts: dict[str, list[str]]
    drafted: set[str]


def cards_by_crate(crates: set[str] | None = None) -> Cards:
    found = Cards({}, {}, set())
    implemented = (
        card_files.implemented()
        if crates is None
        else card_files.implemented(crates=crates)
    )
    for name, path in implemented.items():
        crate = path.parent.parent.name
        if not provisional.outside_corpus(path):
            found.audited.setdefault(crate, []).append(name)
        else:
            found.drafts.setdefault(crate, []).append(name)
            found.drafted.add(slug(name))
    return found


def unnamed_cards(listed: str, unrecorded: Iterable[str]) -> list[str]:
    """The audited cards that `listed`, the text of `corpus.txt`, holds no name of, and the cards
    it names although the corpus leaves them out (`left_out`), each with the remedy.

    A new card, or a draft whose provisional line was deleted, needs names in the corpus. The check
    that compares signatures needs a recorder, so a landing often leaves it to a release train.
    This one reads only text, so it cannot tell that a card's scenarios record nothing:
    `unrecorded` (`UNRECORDED`) names those cards, and one that has a name does not belong there.
    """
    named = {recorded_card(line) for line in listed.splitlines() if "/" in line}
    found = cards_by_crate()
    skipped = set(unrecorded)
    problems = [
        f"{UNRECORDED} lists {name}, which has a recording in data/client/corpus.txt"
        for name in sorted(skipped)
        if slug(name) in named
    ]
    problems += [
        f"data/client/corpus.txt names recordings of {card}/, a card the corpus leaves out "
        f"because its `// Provisional` line says `unread`, `ui` or `sampled`. Delete those lines."
        for card in sorted(named & found.drafted)
    ]
    unnamed = [
        (crate, name)
        for crate, names in sorted(found.audited.items())
        for name in sorted(names)
        if slug(name) not in named and name not in skipped
    ]
    if not unnamed:
        return problems
    prefixes = " ".join(f"{slug(name)}/" for _, name in unnamed)
    return [
        *problems,
        *(
            f"{name} ({crate}) has no recording in data/client/corpus.txt"
            for crate, name in unnamed
        ),
        f"Run `{UPDATE} {prefixes}`. For a card nobody has read, whose `// Provisional` line a "
        f"mechanical edit deleted, put that line back instead. If the command prints no recording "
        f"of a card, add the card to {UNRECORDED}.",
    ]


def chunks(cards: list[str]) -> list[list[str]]:
    """Keep all seats and moments of a recording together, in native pack order."""
    if len(cards) <= _SWEEP_CHUNK:
        return [sorted(cards)]

    # The slash matters when one slug is a prefix of another, e.g. "a-b/" precedes "a/".
    def prefix(name: str) -> str:
        return slug(name) + "/"

    batches: list[list[str]] = [[]]
    for _, group in groupby(sorted(cards, key=prefix), prefix):
        names = list(group)
        if batches[-1] and len(batches[-1]) + len(names) > _SWEEP_CHUNK:
            batches.append([])
        batches[-1].extend(names)
    return batches


def _save(path: Path, body: str) -> None:
    try:
        system.write_atomic_text(path, body)
    except PermissionError:
        if not (system.WINDOWS and path.is_file()):
            raise


def _inspect_part(
    part: Part,
    cards: list[str],
    signatures: Path,
    inspector: Path,
    recorder: Path,
    kept: Path,
) -> Sweep:
    batches = chunks(cards)
    checkpoint: Path | None = None
    results: list[Sweep] = []
    if len(batches) > 1:
        # The snapshot name covers the baseline pack, inspector and measurement inputs.
        # Keep one prefix per selection. The usual corpus-* eviction covers abandoned runs.
        key = json.dumps([part.digest, signatures.name, batches]).encode()
        checkpoint = kept.with_name(
            f"corpus-progress-{hashlib.sha256(key).hexdigest()}.json"
        )
        try:
            saved = json.loads(checkpoint.read_text(encoding="utf-8"))
        except FileNotFoundError:
            pass
        else:
            results = [Sweep(**row) for row in saved]

    for chunk in batches[len(results) :]:
        selected = pack.record(recorder, "--cards", *chunk)
        done = inspect(inspector, selected, "--against", str(signatures))
        results.append(Sweep(**json.loads(output(done, (0, 1)))))
        if checkpoint is not None and len(results) < len(batches):
            _save(checkpoint, json.dumps([asdict(row) for row in results]))
            progress.say(f"{part.crate}: {len(results)}/{len(batches)} chunks")

    # Native corpus --against checks each recording against the same fixed set of
    # signatures. It emits all measurement errors first, then runner::Test errors
    # and excess faults (prefixed with "client:"), each phase in pack order.
    faults = [fault for row in results for fault in row.faults]
    faults.sort(key=lambda fault: fault.startswith("client:"))
    result = Sweep(
        [name for row in results for name in row.missing],
        faults,
        sum(row.tests for row in results),
    )
    _save(kept, json.dumps(asdict(result)))
    if checkpoint is not None:
        checkpoint.unlink(missing_ok=True)
    return result


def _older_than_sources(program: Path) -> bool:
    """Whether a local Cargo program predates its sources or lacks their `.d` file."""
    # Ignite selects published programs by their build input hash. Their Cargo dependency
    # files can refer to another checkout, and the snapshot may contain only the program.
    if any(
        snapshot and program.is_relative_to(snapshot)
        for snapshot in os.environ.get("IGNITE_PROGRAMS", "").split(os.pathsep)
    ):
        return False
    try:
        listed = program.with_suffix(".d").read_text(encoding="utf-8")
    except FileNotFoundError:
        return True
    built = program.stat().st_mtime_ns
    found = False
    for name in re.split(r"(?<!\\) ", listed.partition(": ")[2].strip()):
        source = Path(os.path.normpath(name.replace("\\ ", " ")))
        # Another build can rewrite generated sources without relinking this program.
        if source.is_relative_to(paths.REPO / "target"):
            continue
        try:
            changed = source.stat().st_mtime_ns
        except FileNotFoundError:
            # A build script may name an optional file.
            continue
        if changed > built:
            return True
        found = True
    # A program copied from another checkout names no file of this one.
    return not found


def sweep(
    pending: Iterable[Part],
    inspector: Path,
    recorder: Path,
    *,
    found: Cards | None = None,
) -> Iterable[tuple[Part, Sweep]]:
    """Yield each completed part, keeping its verdict for a resumed sweep of the same sources.

    A part records its selected cards, or its whole crate's audited cards and sampled drafts.
    A result is saved under the sources alone, because two checkouts of the same sources build
    different bytes, so a program older than its sources stops the sweep before it saves one.
    """
    with tempfile.TemporaryDirectory(prefix="client-corpus-") as temp:
        signatures: Path | None = None
        for part in pending:
            if part.cards == ():
                yield part, Sweep([], [], 0)
                continue
            kept = client_paths.cache() / f"corpus-{part.digest}.json"
            if found is None:
                found = cards_by_crate()
            drafted = found.drafted
            if kept.is_file():
                progress.say(f"{part.crate} (cached)")
                result = Sweep(**json.loads(kept.read_text(encoding="utf-8")))
                yield part, without_drafts(result, drafted)
                continue
            if signatures is None:
                for program in (inspector, recorder):
                    if program.is_file() and _older_than_sources(program):
                        raise ValueError(
                            f"{program.name} is older than the sources it is built from; run "
                            f"`ignite test client-corpus:{part.crate}`, which builds first"
                        )
                # A whole sweep takes hours, and the cache is pruned hourly.
                signatures = baseline(inspector, recorder, Path(temp), keep_local=True)
            if part.cards is None:
                cards = found.audited.get(part.crate, []) + [
                    name
                    for name in found.drafts.get(part.crate, [])
                    if sampled(part, name)
                ]
            else:
                cards = list(part.cards)
            result = _inspect_part(part, cards, signatures, inspector, recorder, kept)
            progress.say(f"{part.crate}: {result.tests} tests")
            yield part, without_drafts(result, drafted)


# Ceiling on the combined `--cards` argument length for one `record` invocation so a batched
# multi-crate coverage run stays safely under Windows's 32,767-character CreateProcess limit.
_MAX_CARDS_CMDLINE = 24_000


def _coverage_batches(
    crates_to_check: list[str],
    cards: dict[str, list[str]],
    max_cmdline: int = _MAX_CARDS_CMDLINE,
) -> list[list[str]]:
    """Group `crates_to_check` into ordered batches whose combined `--cards` arguments fit under
    `max_cmdline` characters."""
    batches: list[list[str]] = []
    current: list[str] = []
    current_chars = 0
    for crate in crates_to_check:
        crate_chars = sum(len(name) + 1 for name in cards.get(crate, ()))
        if current and current_chars + crate_chars > max_cmdline:
            batches.append(current)
            current = [crate]
            current_chars = crate_chars
        else:
            current.append(crate)
            current_chars += crate_chars
    if current:
        batches.append(current)
    return batches


def _attribute_batch(
    batch: list[str],
    cards: dict[str, list[str]],
    combined: Sweep,
) -> list[tuple[str, Sweep]]:
    """Split one batched `Sweep` back into per-crate `Sweep` verdicts in `batch` order."""
    if len(batch) == 1:
        return [(batch[0], combined)]
    slug_to_crate = {
        slug(name): crate for crate in batch for name in cards.get(crate, ())
    }
    missing: dict[str, list[str]] = {crate: [] for crate in batch}
    faults: dict[str, list[str]] = {crate: [] for crate in batch}
    for name in combined.missing:
        owner = slug_to_crate.get(recorded_card(name))
        if owner is None:
            for crate in batch:
                missing[crate].append(name)
        else:
            missing[owner].append(name)
    for fault in combined.faults:
        owner = slug_to_crate.get(recorded_card(fault))
        if owner is None:
            for crate in batch:
                faults[crate].append(fault)
        else:
            faults[owner].append(fault)
    return [(crate, Sweep(missing[crate], faults[crate], 0)) for crate in batch]


def _coverage_signatures(inspector: Path, selected: Path, signatures: Path) -> Sweep:
    # The baseline name covers the inspector and measurement inputs as well as the inventory.
    # Hash the actual selected pack so a new recording or different selection gets checked.
    digest = hashlib.sha256(os.fsencode(signatures.name) + b"\0")
    with selected.open("rb") as handle:
        hashlib.file_digest(handle, lambda: digest)
    cached = client_paths.cache() / f"corpus-coverage-v1-{digest.hexdigest()}.json"
    cached.parent.mkdir(parents=True, exist_ok=True)
    with system.file_lock(cached.with_suffix(".lock")):
        try:
            return Sweep(**json.loads(cached.read_text(encoding="utf-8")))
        except (OSError, ValueError, TypeError):
            pass
        done = inspect(
            inspector, selected, "--against", str(signatures), "--signatures"
        )
        result = Sweep(**json.loads(output(done, (0, 1))))
        _save(cached, json.dumps(asdict(result)))
        return result


def coverage(
    crates_to_check: Iterable[str], inspector: Path, recorder: Path
) -> Iterable[tuple[str, Sweep]]:
    """Yield each crate's recordings whose signatures the corpus lacks.

    This is the landing gate's half of the sweep: it computes signatures and never runs the
    interface replay, so interface faults stay in the daily sweep. It records only audited
    cards: the corpus never names a draft's recording. Multiple crates are recorded and checked
    together in batches (bounded by `_MAX_CARDS_CMDLINE`) so `record` and `client --signatures`
    spread work across all granted cores. Retries reuse a completed comparison of the same
    selected pack and baseline snapshot.
    """
    crate_list = list(crates_to_check)
    if not crate_list:
        return
    with tempfile.TemporaryDirectory(prefix="client-corpus-") as temp:
        signatures = baseline(inspector, recorder, Path(temp), keep_local=True)
        cards = cards_by_crate(set(crate_list)).audited
        for batch in _coverage_batches(crate_list, cards):
            batch_cards = sorted(
                name for crate in batch for name in cards.get(crate, ())
            )
            if len(batch) > 1 and not batch_cards:
                for crate in batch:
                    yield crate, Sweep([], [], 0)
                continue
            with pack.pinned(
                lambda: pack.record(recorder, "--cards", *batch_cards)
            ) as selected:
                combined = _coverage_signatures(inspector, selected, signatures)
            yield from _attribute_batch(batch, cards, combined)


def run(arguments: list[str], inspector: Path, recorder: Path) -> int:
    parser = argparse.ArgumentParser(prog="just client corpus")
    parser.add_argument("--sweep", action="store_true", required=True)
    parser.add_argument("--crate", action="append", help="sweep only this card crate")
    args = parser.parse_args(arguments)
    print(
        "just client corpus --sweep"
        + "".join(f" --crate {x}" for x in args.crate or [])
    )
    failed = False
    try:
        for part, result in sweep(parts(args.crate or crates()), inspector, recorder):
            message = result.message()
            print(f"{part.crate}: {result.tests} tests", flush=True)
            if message:
                print(message, file=sys.stderr, flush=True)
                failed = True
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"corpus sweep: {error}", file=sys.stderr)
        return 1
    return int(failed)
