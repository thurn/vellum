"""Validate the client’s tuning files, and its corpus against the recordings pack."""

from __future__ import annotations

import os
import subprocess
from pathlib import Path

from ..client import pack, paths
from ..system import exe
from .client_build import recordings
from . import Listed, Result
from .rust import asked

FAMILY = "client-validation"
# `client data`, which the tuning check runs, opens only the tuning files, profiles and effects
# of `data/client`. It reads none of the family's `digest_inputs` (ignite/checks/client.toml),
# so its digest of them never changes and Ignite leaves them out of its input hash.
TUNING_DIGEST = "reads-no-corpus-file"


def checks() -> list[Listed]:
    return [
        Listed(f"{FAMILY}:tuning", digest=TUNING_DIGEST),
        Listed(f"{FAMILY}:corpus", pack.CORPUS_INPUTS),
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
                found = pack.check_corpus(paths.DATA, recordings(debug))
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
        f"Could not resolve Cargo.lock with --locked; update Cargo.lock if it is stale.\n{detail}"
    ]
