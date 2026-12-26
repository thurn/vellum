"""Validate the client's tuning files, corpus names and generated recordings."""

from __future__ import annotations

import os
import subprocess
import sys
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


def checks() -> list[Listed]:
    return [
        Listed(f"{FAMILY}:tuning", TUNING_INPUTS, digest="tuning-inputs"),
        Listed(f"{FAMILY}:corpus", CORPUS_INPUTS, digest="corpus-inputs"),
    ]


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
                found = pack.corpus_errors(
                    text, {name for name, _ in recording_manifest(debug)}
                )
            else:
                continue
        except (OSError, ValueError, subprocess.CalledProcessError) as error:
            found = [str(error)]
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
