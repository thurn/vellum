"""Validate the client's tuning files, corpus names and generated recordings."""

from __future__ import annotations

import json
import os
import subprocess
import sys
from collections.abc import Sequence
from pathlib import Path

from .. import paths as repo_paths
from ..client import pack, paths
from ..system import exe
from .client_build import recording_manifest, recordings
from . import Listed, Result, listed, report
from .rust import asked

FAMILY = "client-validation"
PACK_CHECK = "client-recording-pack:corpus"
# Runtime files opened by `client data` (TUNING_FILE_NAMES in kit_base, plus
# inspection profiles and effects). Ignite hashes these as tuning inputs even
# though both checks opt out of inheriting them from the shared build.
TUNING_INPUTS: list[str] = [
    "data/client/audit.json",
    "data/client/badges.json",
    "data/client/card.json",
    "data/client/catch-up.json",
    "data/client/flat.json",
    "data/client/frame-rate.json",
    "data/client/hud.json",
    "data/client/input.json",
    "data/client/light.json",
    "data/client/lighting.json",
    "data/client/notices.json",
    "data/client/own.json",
    "data/client/pointer.json",
    "data/client/revealed.json",
    "data/client/shown.json",
    "data/client/slide.json",
    "data/client/tier-probe.json",
    "data/client/verbs.json",
    "data/client/effects/**",
    "data/client/profiles/**",
]
# What can change the corpus check's answer: the recorder, the packages it links
# (without their tests or benches), and the data it names moments from. The daily
# pack audit hashes the wider `pack.CORPUS_INPUTS`.
CORPUS_INPUTS: list[str] = [
    "crate-lib:vellum_record",
    *(
        path
        for path in pack.CORPUS_INPUTS
        if path not in ("engine/crates/**", "client/crates/vellum_record/**")
    ),
]
# Code paths that can affect `client data` even when no tuning JSON changed.
TUNING_CODE_INPUTS: tuple[str, ...] = (
    "client/crates/kit_base/**",
    "client/crates/vellum_inspect/**",
    "tools/src/vellum_tools/ignite/client_validation.py",
    "tools/src/vellum_tools/ignite/client.py",
)
# The records themselves, which neither the corpus nor the tuning check reads.
MECHANICS_RECORDS: list[str] = [
    "data/client/mechanics/**",
    "data/client/mechanics-missing.txt",
]
# What the mechanic records are read against: the cards say which mechanics exist, and the
# rest name what a record may refer to.
MECHANICS_INPUTS: list[str] = [
    "data/audio/manifest.json",
    "data/card-store.tsv",
    "data/catalogs.json",
    "data/client/corpus.txt",
    "data/client/effects/**",
    "data/client/fixtures.json",
    *MECHANICS_RECORDS,
    "data/client/screens.json",
    "data/ui-conventions.json",
    "engine/cards/*/*/*.rs",
    "tools/src/vellum_tools/client/mechanics.py",
    "tools/src/vellum_tools/conventions.py",
    "tools/src/vellum_tools/sprint/calendar.py",
]
# Card-store edits alone do not change the manifest of cards already in the corpus.
CARD_STORE_PATH = "data/card-store.tsv"
CARD_FILE_PATTERN = "engine/cards/*/*/*.rs"
NON_CARD_FILES: frozenset[str] = frozenset({"lib.rs", "build.rs"})


def _matches(path: str, patterns: Sequence[str]) -> bool:
    return any(Path(path).full_match(pattern) for pattern in patterns)


def corpus_slugs(data_dir: Path) -> set[str]:
    """Card slugs named in `corpus.txt` or `conventions/*.json`."""
    slugs: set[str] = set()
    corpus_file = data_dir / "corpus.txt"
    if corpus_file.exists():
        for line in corpus_file.read_text(encoding="utf-8").splitlines():
            slug, slash, _ = line.partition("/")
            if slash and slug:
                slugs.add(slug)
    conventions = data_dir / "conventions"
    if conventions.is_dir():
        for file in conventions.glob("*.json"):
            data = json.loads(file.read_text(encoding="utf-8"))
            for entry in data.get("entries", {}).values():
                recording = entry.get("recording", "")
                slug, slash, _ = recording.partition("/")
                if slash and slug:
                    slugs.add(slug)
    return slugs


def _card_affects_corpus(repo: Path, path: str, slugs: set[str]) -> bool:
    if not Path(path).full_match(CARD_FILE_PATTERN):
        return False
    file_path = Path(path)
    if file_path.name in NON_CARD_FILES:
        return True
    if file_path.stem.replace("_", "-") in slugs:
        return True
    # A few accented cards drop non-ASCII vowels in corpus slugs (e.g. `dandan.rs` -> `dandn`).
    full_path = repo / file_path
    if full_path.exists():
        with full_path.open(encoding="utf-8", errors="replace") as handle:
            if not handle.readline().isascii():
                return True
    return False


def _is_non_corpus_card_file(repo: Path, path: str, slugs: set[str]) -> bool:
    file_path = Path(path)
    return (
        file_path.full_match(CARD_FILE_PATTERN)
        and file_path.name not in NON_CARD_FILES
        and not _card_affects_corpus(repo, path, slugs)
    )


def _gate_paths() -> list[str] | None:
    raw = os.environ.get("IGNITE_GATE_PATHS")
    if raw is None:
        return None
    parsed = json.loads(raw)
    if not isinstance(parsed, list) or not all(isinstance(p, str) for p in parsed):
        raise ValueError("IGNITE_GATE_PATHS must be a JSON array of strings")
    return parsed


def checks(
    edited: Sequence[str] | None = None,
    *,
    repo: Path | None = None,
    data_dir: Path | None = None,
) -> list[Listed]:
    """List validation checks.

    When `IGNITE_GATE_PATHS` is unset (candidate and tip verification), return all
    checks with their full inputs. In the landing gate, skip `corpus` for card-only
    additions that edit only `data/card-store.tsv` and cards not named by the corpus
    or conventions, skip `tuning` when no tuning input changed, and skip `mechanics` when
    none of its inputs changed.
    """
    all_checks = [
        Listed(f"{FAMILY}:tuning", TUNING_INPUTS, digest="tuning-inputs"),
        Listed(f"{FAMILY}:corpus", CORPUS_INPUTS, digest="corpus-inputs"),
        Listed(f"{FAMILY}:mechanics", MECHANICS_INPUTS, digest="mechanics-inputs"),
    ]
    paths_edited = _gate_paths() if edited is None else list(edited)
    if paths_edited is None:
        return all_checks
    if not paths_edited:
        return []
    root = repo_paths.REPO if repo is None else repo
    data = paths.DATA if data_dir is None else data_dir
    slugs = corpus_slugs(data)
    include_tuning = any(
        _matches(p, TUNING_INPUTS) or _matches(p, TUNING_CODE_INPUTS)
        for p in paths_edited
    )
    include_corpus = any(
        p != CARD_STORE_PATH
        and not _matches(p, TUNING_INPUTS)
        and not _is_non_corpus_card_file(root, p, slugs)
        and not _matches(p, MECHANICS_RECORDS)
        for p in paths_edited
    )
    selected: list[Listed] = []
    if include_tuning:
        selected.append(all_checks[0])
    if include_corpus:
        selected.append(all_checks[1])
    if any(_matches(p, MECHANICS_INPUTS) for p in paths_edited):
        selected.append(all_checks[2])
    return selected


def tuning_problems(debug: Path) -> list[str]:
    done = subprocess.run(
        [str(exe(debug / "client")), "data"],
        cwd=paths.WORKSPACE,
        env={**os.environ, "VELLUM_CLIENT_DATA": str(paths.DATA)},
        capture_output=True,
        encoding="utf-8",
        errors="replace",
        check=False,
    )
    if not done.returncode:
        return []
    message = done.stderr.strip() or done.stdout.strip()
    return [message or f"client data: exit {done.returncode}"]


def unmade_fixtures(debug: Path, text: str, listing: set[str]) -> list[str]:
    """The fixtures that `text`, the corpus, names and the recorder cannot make.

    No card crate owns a fixture, so no crate's check reports one. Recording them here refuses
    the landing that breaks one, in any engine or client crate.
    """
    names = sorted(
        {line for line in text.splitlines() if "/" not in line and line in listing}
    )
    if not names:
        return []
    record = exe(debug / "record")
    with pack.pinned(lambda: pack.record(record, pack.RECORDINGS, *names)) as selected:
        entries = pack.read_file(selected, lambda name, _seat: name in names)
    return [
        f"{entry.name} seat {entry.seat} cannot be recorded: {entry.why}"
        for entry in entries
        if entry.deflated is None
    ]


def mechanic_problems() -> list[str]:
    # Imported here because `client-recording-pack` runs through this adapter too, and reads
    # neither the records nor the cards' mechanics.
    from ..client import mechanics
    from ..sprint import calendar

    return mechanics.problems(repo_paths.REPO, calendar.all_mechanics())


def run(debug: Path, requested: list[str]) -> list[Result]:
    results: list[Result] = []
    for name in asked(FAMILY, requested):
        try:
            if name == "tuning":
                found = tuning_problems(debug)
            elif name == "corpus":
                # `client-source:corpus-references` checks the card and fixture
                # names without the pack, on narrower inputs, so this does not.
                text = (paths.DATA / "corpus.txt").read_text(encoding="utf-8")
                listing = recording_manifest(debug, stop_on_missing=True)
                listed_names = {name for name, _ in listing}
                found = pack.corpus_errors(text, listed_names)
                found += unmade_fixtures(debug, text, listed_names)
            elif name == "mechanics":
                found = mechanic_problems()
            else:
                continue
        except (OSError, ValueError, subprocess.CalledProcessError) as error:
            found = [str(error)]
            if isinstance(error, subprocess.CalledProcessError) and error.stderr:
                found.append(error.stderr.strip())
        results.append(
            Result(f"{FAMILY}:{name}", "fail" if found else "pass", "\n".join(found))
        )
    return results


def pack_result(debug: Path) -> Result:
    try:
        expected = recording_manifest(debug)
        problems = pack.check_recordings(recordings(debug), expected)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        problems = [str(error)]
    return Result(PACK_CHECK, "fail" if problems else "pass", "\n".join(problems))


def main(args: list[str]) -> int:
    match args:
        case ["list"]:
            listed([Listed(PACK_CHECK, pack.CORPUS_INPUTS)])
            return 0
        case ["run", check] if check == PACK_CHECK:
            debug = repo_paths.built_program(
                repo_paths.REPO, "client/target/debug/record"
            ).parent
            result = pack_result(debug)
            report([result])
            return int(result.outcome == "fail")
        case _:
            return 1


def lockfile_problems(repo: Path) -> list[str]:
    """Resolve the workspace's dependencies, the client's among them, without compiling or
    changing the lock file at the repository's root."""
    try:
        done = subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--locked"],
            cwd=repo / "client",
            capture_output=True,
            encoding="utf-8",
            errors="replace",
            check=False,
        )
    except OSError as error:
        return [f"Could not check Cargo.lock: {error}"]
    if done.returncode == 0:
        return []
    detail = (
        done.stderr.strip() or f"cargo metadata exited with status {done.returncode}"
    )
    return [
        f"Could not resolve Cargo.lock with --locked; update Cargo.lock if it is stale.\n{detail}"
    ]


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
