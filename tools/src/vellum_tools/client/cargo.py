"""Run Cargo in the native client's workspace."""

import os
import subprocess
from pathlib import Path

from .. import cache_prune, system
from .. import paths as repo_paths
from . import paths

NATIVE_BUILD_MIN_FREE_GB = 20.0


def require_build_space(
    profile: str,
    targets: tuple[str, ...] = (),
    *,
    workspace: Path | None = None,
    env: dict[str, str] | None = None,
) -> None:
    """Make room while keeping both the artifacts and intermediate units this build uses."""
    workspace = workspace or paths.WORKSPACE
    env = dict(os.environ) if env is None else env
    cargo_roots = {
        workspace / env.get("CARGO_BUILD_BUILD_DIR", str(repo_paths.BUILD_DIR)),
        workspace / env.get("CARGO_TARGET_DIR", "target"),
    }
    # With --target, Cargo still uses the unqualified profile for host build scripts and macros.
    cache_prune.require_free_space(
        minimum_gb=NATIVE_BUILD_MIN_FREE_GB,
        protected=tuple(
            root / name for root in cargo_roots for name in (profile, *targets)
        ),
    )


def run(arguments: list[str], env: dict[str, str] | None = None) -> int:
    """Runs cargo with `arguments` in The client's workspace, in `env` (this process's own by
    default), preserving any cloud-pack `CARGO_HOME` alias so the shared build directory is not
    rebuilt."""
    return subprocess.run(
        ["cargo", *arguments],
        cwd=paths.WORKSPACE,
        env=repo_paths.cargo_env(env),
        check=False,
    ).returncode


def build(
    arguments: list[str],
    env: dict[str, str] | None = None,
    *,
    cloud_profile_dir: str | None = None,
) -> int:
    """Runs `cargo <arguments>`, a build in the workspace's own target directory, one at a time
    across every process of this checkout. Cargo's lock on the directory already makes a second
    build wait while another runs. Taking a file lock first (`paths.build_lock`) makes the
    waiting explicit and means a second build usually finds nothing left to do. Large host
    builds name their Cargo profile directory so a cloud worker makes room before launching.
    """
    with system.file_lock(paths.build_lock()):
        if cloud_profile_dir is not None:
            from ..turn_ended import cloud_session

            if cloud_session(os.environ):
                require_build_space(cloud_profile_dir, env=env)
        return run(arguments, env)
