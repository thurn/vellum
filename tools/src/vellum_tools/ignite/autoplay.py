"""List and run reproducible client autoplay checks for Ignite."""

from __future__ import annotations

import hashlib
import json
import os
import re
import secrets
import shutil
import subprocess
import sys
import tempfile
import time
from collections import deque
from collections.abc import Callable
from concurrent.futures import FIRST_COMPLETED, Future, ThreadPoolExecutor, wait
from contextlib import ExitStack
from pathlib import Path
from typing import IO

from .. import paths, system
from . import Listed, Result, listed, report

REGRESSION: str = "client-autoplay"
EXPLORE: str = "client-autoplay-explore"
COMPLETION: str = "client-completion"
# A completion check's candidate-count buckets: the count rounded up to the first of these it
# fits under, or "more" above the last.
BUCKETS: tuple[int, ...] = (3, 7, 15)
DECKS: tuple[str, ...] = (
    "dimir-hogaak",
    "legacy-omni-aluren",
    "legacy-jeskai-control",
    "legacy-deadguy-ale",
    "legacy-eldrazi-aggro",
    "legacy-lands",
    "legacy-badgermole-elves",
    "legacy-doomsday",
    "forgetful-fish",
)
SEEDS: Path = paths.REPO / "data/client/autoplay-seeds.json"
BINARY: Path = paths.built_program(paths.REPO, "client/target/debug/vellum")
BATCH: int = 8 * 2 * len(DECKS)  # every deck on both seats, 8 times


def name(family: str, seed: int, deck: str, seat: int) -> str:
    return f"{family}:{seed}/{deck}/{seat}"


def pinned() -> list[Listed]:
    entries = json.loads(SEEDS.read_text(encoding="utf-8"))
    return [
        Listed(name(REGRESSION, entry["seed"], entry["deck"], entry["seat"]))
        for entry in entries
    ]


def next_checks(state: Path) -> list[Listed]:
    """Reserve seeds before returning them so interrupted batches are never reused."""
    state.parent.mkdir(parents=True, exist_ok=True)
    with system.file_lock(state.with_suffix(".lock")):
        start = (
            int(json.loads(state.read_text())["next"])
            if state.is_file()
            else (secrets.randbits(32) + 1) * (1 << 24)
        )
        state.write_text(json.dumps({"next": start + BATCH}) + "\n")
    return [
        Listed(name(EXPLORE, start + i, DECKS[(i // 2) % len(DECKS)], i % 2))
        for i in range(BATCH)
    ]


# Completion checks that find a real defect not yet fixed, each with what it finds. A listed check
# must pass, so the family leaves these out until the fix lands, and the fix removes its entry.
PENDING: dict[str, str] = {}


# The groups that also get a `/reorder` check: an order of items, and a split that arranges
# cards, whose one-row form orders them on the library. The completer drags only where the
# prompt is such an order, so a two-pile arrange group's `/reorder` finishes as its plain check.
REORDERED: tuple[str, ...] = ("order/", "split/arrange/")


def bucket(candidates: int) -> str:
    """The smallest of `BUCKETS` that is at least `candidates`, or `more`."""
    return next((str(b) for b in BUCKETS if candidates <= b), "more")


def completion_checks(
    rows: list[dict[str, object]],
) -> dict[str, tuple[str, int, bool]]:
    """Each completion check's moment, seat and whether it reorders, from the lines of
    `vellum --completion-list`. Moments are grouped by `(shape, purpose, seat, bucket)` and the
    one whose name sorts first is the group's check, `completion/<shape>/<purpose>/<seat>/<bucket>`.
    An `order` group, and a `split/arrange` group (which holds the prompts that order a row of
    cards on the library, such as Doomsday's), also gets `/reorder`, which drags the first item
    last before finishing.
    """
    first: dict[str, tuple[str, int]] = {}
    for row in sorted(rows, key=lambda r: (str(r["name"]), int(str(r["seat"])))):
        key = "/".join(
            [
                str(row["shape"]),
                str(row["purpose"]),
                str(row["seat"]),
                bucket(int(str(row["candidates"]))),
            ]
        )
        first.setdefault(key, (str(row["name"]), int(str(row["seat"]))))
    checks: dict[str, tuple[str, int, bool]] = {}
    for key, (moment, seat) in sorted(first.items()):
        checks[f"{COMPLETION}:completion/{key}"] = (moment, seat, False)
        if key.startswith(REORDERED):
            checks[f"{COMPLETION}:completion/{key}/reorder"] = (moment, seat, True)
    return {check: play for check, play in checks.items() if check not in PENDING}


COMPLETION_CACHE_VERSION: int = 1
COMPLETION_CACHE_PREFIX: str = "ignite-completion-rows-"
COMPLETION_CACHE_LIMIT: int = 8
REQUIRED_ROW_KEYS: frozenset[str] = frozenset(
    {"name", "seat", "shape", "purpose", "candidates"}
)


def _file_sha256(path: Path) -> str:
    with path.open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def _validate_completion_row(value: object) -> dict[str, object]:
    """Validate one completion row from `vellum --completion-list` or the cache."""
    if not isinstance(value, dict):
        raise ValueError(
            f"completion row must be an object, got {type(value).__name__}"
        )
    missing = REQUIRED_ROW_KEYS - value.keys()
    if missing:
        raise ValueError(f"completion row missing keys: {sorted(missing)}")
    name = value["name"]
    seat = value["seat"]
    shape = value["shape"]
    purpose = value["purpose"]
    candidates = value["candidates"]
    if not isinstance(name, str) or not name:
        raise ValueError(f"invalid completion row name: {name!r}")
    if isinstance(seat, bool) or not isinstance(seat, int) or seat not in (0, 1):
        raise ValueError(f"invalid completion row seat: {seat!r}")
    if not isinstance(shape, str) or not shape:
        raise ValueError(f"invalid completion row shape: {shape!r}")
    if not isinstance(purpose, str) or not purpose:
        raise ValueError(f"invalid completion row purpose: {purpose!r}")
    if (
        isinstance(candidates, bool)
        or not isinstance(candidates, int)
        or candidates < 0
    ):
        raise ValueError(f"invalid completion row candidates: {candidates!r}")
    return {
        "name": name,
        "seat": seat,
        "shape": shape,
        "purpose": purpose,
        "candidates": candidates,
    }


def _read_cached_completion_rows(
    path: Path, pack_name: str, pack_sha: str, binary_sha: str
) -> list[dict[str, object]] | None:
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None
    if not isinstance(raw, dict):
        return None
    if (
        raw.get("version") != COMPLETION_CACHE_VERSION
        or raw.get("pack_name") != pack_name
        or raw.get("pack_sha256") != pack_sha
        or raw.get("binary_sha256") != binary_sha
    ):
        return None
    rows = raw.get("rows")
    if not isinstance(rows, list):
        return None
    try:
        return [_validate_completion_row(row) for row in rows]
    except ValueError:
        return None


def _prune_completion_cache(cache_dir: Path, keep: Path | None = None) -> None:
    entries: list[tuple[float, Path]] = []
    for candidate in cache_dir.glob(f"{COMPLETION_CACHE_PREFIX}*.json"):
        try:
            entries.append((candidate.stat().st_mtime, candidate))
        except OSError:
            continue
    entries.sort(key=lambda item: item[0], reverse=True)
    for _, old in entries[COMPLETION_CACHE_LIMIT:]:
        if keep is not None and old == keep:
            continue
        try:
            old.unlink()
        except OSError:
            pass


def _completion_cache_path(pack_sha: str, binary_sha: str) -> Path:
    from ..client import paths as client_paths

    return (
        client_paths.cache()
        / f"{COMPLETION_CACHE_PREFIX}{pack_sha[:16]}-{binary_sha[:16]}.json"
    )


def _write_cached_completion_rows(
    path: Path,
    pack_name: str,
    pack_sha: str,
    binary_sha: str,
    rows: list[dict[str, object]],
) -> None:
    payload = {
        "version": COMPLETION_CACHE_VERSION,
        "pack_name": pack_name,
        "pack_sha256": pack_sha,
        "binary_sha256": binary_sha,
        "rows": rows,
    }
    try:
        system.write_atomic_text(path, json.dumps(payload))
    except PermissionError:
        if not (system.WINDOWS and path.is_file()):
            raise
    _prune_completion_cache(path.parent, keep=path)


def completion_rows() -> list[dict[str, object]]:
    # Listing the first decision of a recorded game opens the pack before it prints a row.
    # Always validate/ensure the pack first, then reuse validated ordered rows when both the
    # complete pack contents and the reader binary match the cache entry.
    from .client_build import recordings, timed

    pack = recordings(BINARY.parent)
    cache_key: tuple[str, str, Path] | None = None
    try:
        pack_sha = _file_sha256(pack)
        binary_sha = _file_sha256(BINARY)
        cache_path = _completion_cache_path(pack_sha, binary_sha)
        cache_key = (pack_sha, binary_sha, cache_path)
    except OSError:
        cache_key = None

    if cache_key is not None:
        pack_sha, binary_sha, cache_path = cache_key
        cached = _read_cached_completion_rows(
            cache_path, pack.name, pack_sha, binary_sha
        )
        if cached is not None:
            return cached

    with timed("completion list"):
        done = subprocess.run(
            [str(BINARY), "--completion-list"],
            cwd=paths.REPO / "client",
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            check=False,
        )
    if done.returncode:
        raise SystemExit(
            done.stderr.strip() or f"vellum --completion-list: exit {done.returncode}"
        )
    rows = [
        _validate_completion_row(json.loads(line))
        for line in done.stdout.splitlines()
        if line.strip()
    ]
    if cache_key is not None:
        pack_sha, binary_sha, cache_path = cache_key
        _write_cached_completion_rows(cache_path, pack.name, pack_sha, binary_sha, rows)
    return rows


# Passed games, one empty file each, in a directory named by the program and this adapter. A play
# opens no file of the checkout, so its program and arguments fix what it does, and a retry need
# not play it again. A failure is never kept.
PASS_DIR: str = "ignite-autoplay-passes"
PASS_BUILDS_KEPT: int = 8


def pass_markers(
    games: dict[str, tuple[list[str], str]],
) -> dict[str, Path]:
    """The file that records each check's pass, from its arguments to `vellum` and the digest of
    the recording it stands for (empty when it stands for none). Empty when the program cannot
    be read, so that every game is played.
    """
    from ..client import paths as client_paths

    try:
        program = _file_sha256(BINARY) + _file_sha256(Path(__file__))
    except OSError:
        return {}
    build = hashlib.sha256(program.encode()).hexdigest()[:32]
    kept = client_paths.cache() / PASS_DIR / build
    return {
        check: kept / hashlib.sha256(json.dumps(game).encode()).hexdigest()
        for check, game in games.items()
    }


def _keep_pass(marker: Path) -> None:
    """Records a pass and drops the passes of all but the newest programs. A cache that cannot
    be written only costs a replay."""
    try:
        marker.parent.mkdir(parents=True, exist_ok=True)
        marker.touch()
        builds = sorted(
            marker.parent.parent.iterdir(),
            key=lambda build: build.stat().st_mtime,
            reverse=True,
        )
    except OSError:
        return
    for old in builds[PASS_BUILDS_KEPT:]:
        if old != marker.parent:
            shutil.rmtree(old, ignore_errors=True)


def recording_digests(moments: set[tuple[str, int]]) -> dict[tuple[str, int], str]:
    """A digest of each `(moment, seat)` recording in the pack. A moment the pack does not
    hold, or an unreadable pack, has none."""
    from ..client import pack
    from .client_build import recordings

    try:
        entries = pack.read(recordings(BINARY.parent).read_bytes())
    except (OSError, ValueError):
        return {}
    return {
        (entry.name, entry.seat): hashlib.sha256(entry.deflated).hexdigest()
        for entry in entries
        if (entry.name, entry.seat) in moments and entry.deflated is not None
    }


def cards_for_recordings(
    moments: list[str] | set[str], path: Path | None = None
) -> dict[str, list[str]]:
    """Like `client.cards_by_recording`, but when the full `ignite-cards-<pack>.json` cache is
    absent, scans only entries whose name is in `moments` without rewriting the full seen cache.
    """
    from ..client import pack
    from ..client import paths as client_paths
    from . import client

    if not moments:
        return {}
    wanted = set(moments)
    if path is None:
        path = client.pack_path()
    kept = client_paths.cache() / f"ignite-cards-{path.name}.json"
    if kept.exists():
        cached: dict[str, list[str]] = json.loads(kept.read_text())
        return {name: cached[name] for name in wanted if name in cached}
    names = client.card_names()
    by_deck = client.fixture_deck_cards(names)
    try:
        entries = pack.read(path.read_bytes())
    except ValueError as error:
        raise SystemExit(f"{path}: {error}") from error
    selected = [entry for entry in entries if entry.name in wanted]
    return client.recording_cards(
        pack.names_seen(selected, names, keep=False), names, by_deck
    )


def completion_list() -> list[Listed]:
    from .client_build import recordings

    checks = completion_checks(completion_rows())
    wanted = sorted({moment for moment, _, _ in checks.values()})
    cards = cards_for_recordings(wanted, path=recordings(BINARY.parent))
    return [
        Listed(check, cards.get(moment, [])) for check, (moment, _, _) in checks.items()
    ]


# The seed of a completion run. A scenario run takes no random actions, so it has no effect.
COMPLETION_SEED: int = 1


def completion_args(wanted: tuple[str, int, bool]) -> list[str]:
    moment, seat, reorder = wanted
    card, _, scenario = moment.partition("/")
    return [
        "--autoplay",
        str(COMPLETION_SEED),
        "--scenario",
        f"{card}/{scenario}",
        "--seat",
        str(seat),
        *(["--reorder"] if reorder else []),
    ]


def run_completion(check: str, wanted: tuple[str, int, bool]) -> Result:
    command = [str(BINARY), *completion_args(wanted)]
    result = subprocess.run(
        command,
        cwd=paths.REPO / "client",
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        check=False,
    )
    if result.returncode:
        output = (result.stderr + result.stdout).strip()
        return Result(
            check, "fail", f"{output}\nrepeat: vellum {' '.join(command[1:])}"
        )
    return Result(check, "pass")


def run_completions(names: list[str]) -> bool:
    """Plays the named completion checks at the granted core count; returns whether any failed."""
    listed_checks = completion_checks(completion_rows())
    plays: dict[str, tuple[str, int, bool]] = {}
    for name in names:
        if name not in listed_checks:
            raise ValueError(f"unknown completion check: {name}")
        plays[name] = listed_checks[name]
    digests = recording_digests({(moment, seat) for moment, seat, _ in plays.values()})
    markers = pass_markers(
        {
            name: (completion_args(wanted), digests[wanted[:2]])
            for name, wanted in plays.items()
            if wanted[:2] in digests
        }
    )
    return run_all(
        names, lambda name: run_completion(name, plays[name]), markers=markers
    )


def run_pinned(checks: list[str]) -> bool:
    """Plays the named pinned games that have not passed with this program."""
    games: dict[str, tuple[list[str], str]] = {}
    for check in checks:
        seed, deck, seat = _game(check)
        games[check] = (["--autoplay", seed, "--deck", deck, "--seat", seat], "")
    return run_all(checks, markers=pass_markers(games))


def _game(check: str) -> tuple[str, str, str]:
    match = re.fullmatch(r"(client-autoplay(?:-explore)?):(\d+)/([a-z-]+)/(0|1)", check)
    if not match or match[3] not in DECKS or int(match[2]) >= 2**64:
        raise ValueError(f"invalid autoplay check: {check}")
    return match[2], match[3], match[4]


class Worker:
    """One game at a time, so even an abrupt exit identifies exactly one failed check."""

    def __init__(self) -> None:
        self.child: ExitStack[bool | None] = ExitStack()
        self.process: subprocess.Popen[str] | None = None
        # A file lets a panic write more than a pipe buffer before the worker replies.
        self.errors: IO[bytes] = tempfile.TemporaryFile()

    def close(self) -> None:
        # Closing stdin ends the batch. Popen then waits for the child.
        self.child.close()
        self.errors.close()

    def play(self, check: str) -> Result:
        seed, deck, seat = _game(check)
        self.errors.seek(0)
        self.errors.truncate()
        process = self.process
        if process is None or process.poll() is not None:
            self.child.close()
            process = subprocess.Popen(
                [str(BINARY), "--autoplay-batch"],
                cwd=paths.REPO / "client",
                bufsize=0,
                stdin=subprocess.PIPE,
                stdout=subprocess.PIPE,
                stderr=self.errors,
                encoding="utf-8",
                errors="replace",
            )
            self.process = self.child.enter_context(process)
        request, reply = process.stdin, process.stdout
        assert request is not None and reply is not None
        try:
            request.write(f"{seed} {deck} {seat}\n")
            request.flush()
            line = reply.readline()
            if not line:
                raise EOFError("worker exited without a result")
            match json.loads(line):
                case {"Ok": str()}:
                    return Result(check, "pass")
                case {"Err": str(message)}:
                    failure = message
                case _:
                    raise ValueError(f"invalid worker reply: {line.strip()}")
        except (EOFError, OSError, ValueError) as error:
            # Never replay an in-flight game and risk hiding a crash. Replace this worker
            # on the next check, including when its stream lost synchronization.
            if not isinstance(error, EOFError):
                process.kill()
            self.child.close()
            self.process = None
            failure = (
                f"{error} (exit {process.returncode})\n"
                f"repeat: vellum --autoplay {seed} --deck {deck} --seat {seat}"
            )
        self.errors.seek(0)
        diagnostics = self.errors.read().decode("utf-8", errors="replace")
        return Result(check, "fail", (diagnostics + failure).strip())


def _cores() -> int:
    """Return the core count Ignite grants now, or the host CPU count outside Ignite."""
    cores_file = os.environ.get("IGNITE_CORES_FILE")
    if cores_file:
        try:
            return max(1, int(Path(cores_file).read_text(encoding="utf-8").strip()))
        except (OSError, ValueError):
            pass
    return max(1, int(os.environ.get("IGNITE_CORES") or os.cpu_count() or 1))


# How often, in seconds, `run_all` rereads the grant while every running game is unfinished.
GRANT_POLL: float = 1.0


def run_all(
    checks: list[str],
    play: Callable[[str], Result] | None = None,
    granted: Callable[[], int] = _cores,
    poll: float = GRANT_POLL,
    markers: dict[str, Path] | None = None,
) -> bool:
    """Plays `checks` with as many games at once as Ignite grants cores, and reports each result
    as its game ends. Returns whether any failed.

    The family says `grows = true`, so Ignite raises the grant in `IGNITE_CORES_FILE` as cores
    free up. A pool sized once at the start kept the grant it began with: in a 4-core cloud
    container, a landing gate that started the family while builds held the other cores ran the
    325 pinned games one at a time and was killed at Ignite's 15-minute hang limit, though no
    game hung. So the grant is read again whenever a game ends and every `poll` seconds.
    Reporting in completion order, not list order, means a run that is killed still reports
    every game that finished.

    Each game that ends also prints a line to stderr, which Ignite's supervisor writes to the
    command's output log. Ignite ends a check command as hung when that log has not grown for
    its hang limit (at least 15 minutes), and the results go to a separate file, so a run whose
    games all passed wrote nothing to the log from start to end. Its limit then measured the
    whole run, not one stalled game. In a 4-core cloud container the gate's run of the 325
    pinned games outlasted that limit, and the 63 games it had not yet played were reported
    as hung, though each passed when rerun alone. The line restarts that timer, so only a stretch
    with no game ending, as when every running game waits forever, counts as a hang. Each line
    gives the game's wall time, so the saved output shows which games were slow.

    A check whose file in `markers` exists passed before and is reported without a game. Each
    check that passes now gets its file.
    """
    markers = markers or {}
    reused = [c for c in checks if c in markers and markers[c].is_file()]
    if reused:
        report([Result(check, "pass") for check in reused])
        for check in reused:
            _keep_pass(markers[check])
        print(
            f"{len(reused)} of {len(checks)} passed before with the same program",
            file=sys.stderr,
            flush=True,
        )
    pending = deque(c for c in checks if c not in set(reused))
    running: dict[Future[tuple[Result, float]], Worker | None] = {}
    idle: list[Worker] = []
    failed = False
    ended = len(reused)

    def timed(check: str, game: Callable[[str], Result]) -> tuple[Result, float]:
        began = time.monotonic()
        result = game(check)
        return result, time.monotonic() - began

    # The pool makes a thread only when no idle one is free, so it holds about as many threads
    # as the largest grant, not one per check.
    with (
        ExitStack() as workers,
        ThreadPoolExecutor(max_workers=max(1, len(checks))) as pool,
    ):
        while pending or running:
            limit = granted()
            # Let games finish if the grant falls, then retire surplus workers.
            while idle and len(running) + len(idle) > limit:
                idle.pop().close()
            while pending and len(running) < limit:
                worker = None
                game = play
                if game is None:
                    if not idle:
                        new = Worker()
                        workers.callback(new.close)
                        idle.append(new)
                    worker = idle.pop()
                    game = worker.play
                running[pool.submit(timed, pending.popleft(), game)] = worker
            done, _ = wait(running, timeout=poll, return_when=FIRST_COMPLETED)
            for future in done:
                worker = running.pop(future)
                if worker is not None:
                    idle.append(worker)
                result, seconds = future.result()
                report([result])
                if result.outcome == "pass" and result.check in markers:
                    _keep_pass(markers[result.check])
                ended += 1
                print(
                    f"{result.check}: {result.outcome} in {seconds:.1f} s "
                    f"({ended} of {len(checks)})",
                    file=sys.stderr,
                    flush=True,
                )
                failed |= result.outcome == "fail"
    return failed


def main(args: list[str]) -> int:
    match args:
        case [family, "list"] if family == REGRESSION:
            listed(pinned())
        case [family, "list"] if family == EXPLORE:
            listed([])
        case [family, "next"] if family == EXPLORE:
            listed(next_checks(paths.cache_root() / "ignite/autoplay.json"))
        case [family, "list"] if family == COMPLETION:
            listed(completion_list())
        case [family, "run", *checks] if family == COMPLETION:
            return int(run_completions(checks))
        case [family, "run", *checks] if family == REGRESSION:
            return int(run_pinned(checks))
        case [family, "run", *checks] if family == EXPLORE:
            return int(run_all(checks))
        case _:
            print("usage: autoplay <family> list|next|run [checks...]", file=sys.stderr)
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
