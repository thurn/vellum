"""Where The client's files are."""

from __future__ import annotations

import hashlib
from pathlib import Path

from .. import paths

# Run Cargo here to write binaries to client/target. The workspace manifest, lock file
# and shared build directory are one level up.
WORKSPACE: Path = paths.REPO / "client"
DATA: Path = paths.REPO / "data" / "client"
FIXTURE_DEFINITIONS = "data/client/fixtures.json"


def cache() -> Path:
    """The client's part of the per-machine cache, `$VELLUM_CACHE/b3d`."""
    path = paths.cache_root() / "b3d"
    path.mkdir(parents=True, exist_ok=True)
    return path


def build_lock(workspace: Path | None = None) -> Path:
    """The lock under which one build at a time runs in this checkout's the client build
    directory (`cargo.build`). It lives in the cache, named for the workspace's path, so that it
    adds no file to the checkout."""
    workspace = workspace or WORKSPACE
    digest = hashlib.sha256(str(workspace.resolve()).encode()).hexdigest()[:16]
    return cache() / f"build-{digest}.lock"
