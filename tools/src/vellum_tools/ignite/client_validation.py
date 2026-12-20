"""Validate the client’s tuning and corpus, including scenario names at landing."""

from __future__ import annotations

import hashlib
import os
import subprocess
from pathlib import Path

from ..client import pack, paths
from ..system import exe
from .client_build import recordings
from . import Listed, Result, recording_references, stage_history
from .rust import asked
from .script import RUNTIME_DATA

FAMILY = "client-validation"


def checks() -> list[Listed]:
    return [
        Listed(f"{FAMILY}:tuning"),
        Listed(f"{FAMILY}:corpus", pack.CORPUS_INPUTS),
    ]


CORPUS_NAMES = "client-source:corpus-names"


def edited_scenarios() -> list[str] | None:
    """A missing history requires full discovery. An empty edit needs no generation."""
    history = stage_history.read()
    if not history.supplied_paths:
        return None
    return sorted(
        path
        for path in history.paths
        if path.startswith(
            (recording_references.LIBRARY + "/", *recording_references.NAMING_PATHS)
        )
        or recording_references.card_path(path)
    )


def corpus_gate() -> list[Listed]:
    """A landing that edits the scenario generator (`recording_references.GENERATOR`) lists the
    check for every card, so a renumbering is refused at the landing that caused it."""
    edited = edited_scenarios()
    if edited == []:
        return []
    # Two landings can reach the same tree by editing different cards. A pass
    # for one selection cannot stand in for another on identical source files.
    digest = hashlib.sha256("\0".join(edited or []).encode()).hexdigest()
    inputs = [
        "crate-lib:vellum_cli_main",
        "crate-lib:vellum_workspace_hack",
        "engine/.cargo/config.toml",
        *RUNTIME_DATA,
        recording_references.CARD_POOL,
        "data/client/corpus.txt",
        paths.FIXTURE_DEFINITIONS,
        "tools/src/vellum_tools/ignite/recording_references.py",
        "tools/src/vellum_tools/ignite/script.py",
    ]
    return [Listed(CORPUS_NAMES, inputs, digest=digest)]


def corpus_names(root: Path) -> Result:
    """Only a gate that can rename recordings needs the engine. Build the CLI
    in the shared test profile before reading names, even on a cold Linux tree."""
    refs = recording_references
    try:
        edited = edited_scenarios()
        if edited == []:
            return Result(CORPUS_NAMES, "pass")
        checks = refs.listing(root)
        if edited is not None and all((root / path).is_file() for path in edited):
            checks = refs.affected(checks, edited)
        if not checks:
            return Result(CORPUS_NAMES, "pass")
        done = subprocess.run(
            [
                "cargo",
                "build",
                "--quiet",
                "--locked",
                "--profile",
                "test",
                "-p",
                "vellum_cli_main",
                "-p",
                "vellum_workspace_hack",
                "--bin",
                "vellum_cli",
            ],
            cwd=root / "engine",
            capture_output=True,
            encoding="utf-8",
            errors="replace",
            check=False,
        )
        if done.returncode:
            return Result(
                CORPUS_NAMES, "fail", done.stderr.strip() or "Cannot build vellum_cli"
            )
        found = refs.problems(root, [entry.check for entry in checks])
    except (OSError, ValueError) as error:
        return Result(CORPUS_NAMES, "fail", str(error))
    errors = [error for group in found.values() for error in group]
    return Result(CORPUS_NAMES, "fail" if errors else "pass", "\n".join(errors))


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
                found = recording_references.static_problems(
                    paths.DATA.parent.parent
                ) or pack.check_corpus(paths.DATA, recordings(debug))
            else:
                continue
        except (OSError, ValueError, subprocess.CalledProcessError) as error:
            found = [str(error)]
        results.append(
            Result(f"{FAMILY}:{name}", "fail" if found else "pass", "\n".join(found))
        )
    return results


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
        f"Could not resolve Cargo.lock with --locked. Refresh Cargo.lock if it is stale.\n{detail}"
    ]
