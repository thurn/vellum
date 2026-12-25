"""Where things are: this checkout, its parts, the per-machine cache, the agent."""

from __future__ import annotations

import os
import subprocess
import sys
from collections.abc import Mapping
from pathlib import Path

# tools/src/vellum_tools/paths.py: the checkout (a worktree or the main checkout) is four up.
REPO: Path = Path(__file__).resolve().parents[3]

# `vl`, run by a `vl` command as a child with the same interpreter.
BY: list[str] = [sys.executable, "-m", "vellum_tools.cli"]
ENGINE: Path = REPO / "engine"
CLIENT: Path = REPO / "client"
TOOLS: Path = REPO / "tools"

# The repository's one Cargo workspace: its root manifest, its lock file and the build directory
# that the engine's and the client's builds share (`build-dir` in `engine/.cargo/config.toml` and
# `client/.cargo/config.toml`). Each side's binaries stay in its own `target`.
MANIFEST: Path = REPO / "Cargo.toml"
LOCK: Path = REPO / "Cargo.lock"
BUILD_DIR: Path = REPO / "target"


def built_program(root: Path, program: str) -> Path:
    """The program an Ignite build product made in the checkout `root`, given by its path there
    without Windows's `.exe`.

    A check runs a copy that no build replaces while it runs, from one of the snapshot
    directories that Ignite names in `IGNITE_PROGRAMS`. Any other command, and a check whose
    product has no copy, uses the file in the checkout."""
    if sys.platform == "win32":
        program += ".exe"
    for snapshot in os.environ.get("IGNITE_PROGRAMS", "").split(os.pathsep):
        if snapshot and (copy := Path(snapshot) / program).is_file():
            return copy
    return root / program


def own_target_args(target: Path) -> list[str]:
    """Keep a separate Cargo build's units under its own lock. --target-dir alone leaves
    intermediate units in the workspace's shared build directory."""
    return [
        "--target-dir",
        str(target),
        "--config",
        f'build.build-dir="{target.as_posix()}"',
    ]


def own_target_env(target: Path) -> dict[str, str]:
    """The variables that give a build its own target and build directory, `target`, so that it
    keeps its own units and its own lock on them instead of sharing [`BUILD_DIR`]."""
    return {"CARGO_TARGET_DIR": str(target), "CARGO_BUILD_BUILD_DIR": str(target)}


# Environment variables that mark a run as an agent's: it must stay windowless and silent.
# The Ignite daemon runs `ignite run` commands without the caller's environment, so a command an
# agent ran that way carried none of the others and `just client app` opened a fullscreen
# window. `IGNITE_HANDLE` names the run and is set in every one.
AGENT_ENV = (
    "CLAUDECODE",
    "CLAUDE_CODE_SESSION_ID",
    "CODEX_THREAD_ID",
    "IGNITE_SESSION",
    "IGNITE_HANDLE",
    "CI",
)


def default_cache() -> Path:
    """~/Library/Caches/vellum on macOS, %LOCALAPPDATA%\vellum on Windows and
    $XDG_CACHE_HOME/vellum (or ~/.cache/vellum) on Linux. The Rust tools copy this rule
    (`vellum_inspect::pack::machine_cache`, `vellum_cli::match_log::cache`,
    `vellum_client::places`), as do efficiency/src/vellum_efficiency/paths.py and
    tools/cloud/setup.sh."""
    local = os.environ.get("LOCALAPPDATA")
    if sys.platform == "win32" and local:
        return Path(local) / "vellum"
    if sys.platform == "darwin":
        return Path.home() / "Library" / "Caches" / "vellum"
    xdg = os.environ.get("XDG_CACHE_HOME")
    return (Path(xdg) if xdg else Path.home() / ".cache") / "vellum"


def cache_root() -> Path:
    """The per-machine cache shared by every checkout: $VELLUM_CACHE, else the default."""
    root = os.environ.get("VELLUM_CACHE")
    path = Path(root) if root else default_cache()
    path.mkdir(parents=True, exist_ok=True)
    return path


def is_agent() -> bool:
    return any(os.environ.get(name) for name in AGENT_ENV)


def main_checkout(checkout: Path | None = None) -> Path | None:
    """The main checkout this worktree belongs to (itself, outside a worktree)."""
    run = subprocess.run(
        ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"],
        cwd=checkout or REPO,
        capture_output=True,
        text=True,
        check=False,
    )
    if run.returncode:
        return None
    common = Path(run.stdout.strip())
    return common.parent if common.name == ".git" else common


def worktree_paths() -> list[Path]:
    """The paths of this repository's worktrees, the main checkout's included; none if git
    could not list them."""
    listing = subprocess.run(
        ["git", "-C", str(REPO), "worktree", "list", "--porcelain"],
        capture_output=True,
        text=True,
        check=False,
    ).stdout
    return [
        Path(line.removeprefix("worktree "))
        for line in listing.splitlines()
        if line.startswith("worktree ")
    ]


def worktree_names() -> list[str]:
    """The names of this repository's worktrees, the main checkout's included; none if git
    could not list them."""
    return [path.name for path in worktree_paths()]


# Clippy gets its own target directory too. Cargo holds one lock on a target directory for the
# whole of a command, and clippy's units (check metadata) are not the ones `cargo build` and
# `cargo test` produce, so the two share no work but did wait on each other: in the old fast
# check, clippy printed "Blocking waiting for file lock on build directory" while the browser,
# script and oracle steps built `vellum_cli` ([`CLI_BUILD`]), and from 2026-11-14 to 16 it was killed at
# the 180 s hard limit in 102 of 160 runs. In its own directory it runs beside the build.
CLIPPY_TARGET: Path = ENGINE / "target" / "clippy"


# The target directory of the binaries `vl` runs while other work builds: on Windows, one of
# their own. Windows replaces no running binary, so a Rust test build would fail to relink
# a binary a browser check is running, and the other way round.
RUN_TARGET: Path = (
    ENGINE / "target" / "run" if sys.platform == "win32" else ENGINE / "target"
)


# The packages every engine Rust build leaves out: a cold build of their iroh dependencies is slow,
# so the iroh transport and the test relay it dev-depends on have a check family of their own
# (`iroh` in ignite/checks/rest.toml).
NIGHTLY_PACKAGES = ("vellum_link_iroh", "vellum_test_relay")


# The CLI and scenario binaries select `vellum_workspace_hack` to match the dependency features
# of the Rust test builds (`workspace.build_scope`). Selecting `vellum_card_build` as well, or leaving it out, gives the same
# units only while the engine's `test` profile leaves `lto` at its default (the root `Cargo.toml` says why).
CLI_SCOPE: list[str] = [
    "-p",
    "vellum_cli_main",
    "-p",
    "vellum_cards",
    "-p",
    "vellum_workspace_hack",
    "-p",
    "vellum_card_build",
]

# The command that builds the binaries the checks run: `vellum_cli` for the script checks, the
# fixture recordings of the browser checks and the spec pages, and `vellum_scenario` for the
# oracle checks' scenario dump. It must build the same units as the tests
# step, which shares the target directory with it. `cargo test` builds every library in the
# `test` profile, and Cargo's hash for a unit also depends on which packages the command names,
# so `cargo build -p vellum_cli` compiled the rules, the engine, every card crate and the CLI a
# second time, in the `dev` profile, while the other steps waited on Cargo's lock on the target
# directory. In the old fast check on 2026-11-14 and 15, 69 of 176 rust:clippy runs were killed at
# the 180 s limit while waiting on that lock. Built over [`CLI_SCOPE`] in the `test` profile,
# whichever of the two runs second compiles nothing the first did: after edits to vellum_kernel
# and vellum_session and the tests step's build, this command only linked the CLI, in 2 s. The
# binaries land in target/debug. tools/tests/test_cli_build.py keeps the features the same.
CLI_BUILD: list[str] = [
    "cargo",
    "build",
    "--locked",
    "--quiet",
    "--profile",
    "test",
    *CLI_SCOPE,
    # With the libraries named too, Cargo hashes them as `cargo test` does; with `--bin` alone,
    # vellum_kernel, vellum_session, vellum_rules and vellum_engine still compiled a second time.
    "--lib",
    "--bin",
    "vellum_cli",
    "--bin",
    "vellum_scenario",
]


def run_target_vars() -> dict[str, str]:
    """The variables for cargo building a binary `vl` runs ([`RUN_TARGET`]). Outside Windows
    that is `engine/target`, which `engine/.cargo/config.toml` names already, with the shared
    build directory; on Windows, a target and build directory of its own."""
    if RUN_TARGET == ENGINE / "target":
        return {
            "CARGO_TARGET_DIR": str(RUN_TARGET),
            "CARGO_BUILD_BUILD_DIR": str(BUILD_DIR),
        }
    return own_target_env(RUN_TARGET)


def cargo_env(base: Mapping[str, str] | None = None) -> dict[str, str]:
    """The environment for any Cargo command in this checkout, engine or client.

    Ignite gives its builds the cloud pack's Cargo home, while a shell command such as
    `just set check` inherits the session's alias. Even two links to the same registry give
    Cargo different source fingerprints and invalidate the shared `target` build directory.
    Follow the lease's record only while it still points to the caller's own Cargo home.
    """
    env = dict(os.environ if base is None else base)
    record = REPO.with_name(f".{REPO.name}.cloud-pack-cargo-home")
    try:
        alias = Path(record.read_text().strip())
        home = env.get("CARGO_HOME") or Path.home() / ".cargo"
        if alias.is_absolute() and alias.samefile(home):
            env["CARGO_HOME"] = str(alias)
    except OSError:
        pass
    return env


def run_env() -> dict[str, str]:
    """The environment for cargo building a binary `vl` runs ([`RUN_TARGET`])."""
    return {**cargo_env(), **run_target_vars()}


def clippy_env() -> dict[str, str]:
    """The environment for cargo clippy ([`CLIPPY_TARGET`])."""
    return {**os.environ, **own_target_env(CLIPPY_TARGET)}
