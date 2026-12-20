"""Inputs to each ingest stage, captured before any temporary card enters the catalog."""

from __future__ import annotations

import hashlib
import json
import os
import platform
import subprocess
import sys
import uuid
from collections import defaultdict
from pathlib import Path

from .. import card, paths, system

TOOLS = "tools/src/vellum_tools/"
STEPS: str = TOOLS + "card_ingest/steps/"


def digest(value: object) -> str:
    return hashlib.sha256(
        json.dumps(value, sort_keys=True, allow_nan=False).encode()
    ).hexdigest()


def contents(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def files(root: Path) -> str:
    """Include every file, even one outside Git that a directory scan would see."""
    if root.is_file():
        return contents(root)
    if not root.is_dir():
        raise FileNotFoundError(root)
    entries: dict[str, str] = {}
    for directory, dirs, names in root.walk(on_error=raise_error):
        if any((directory / name).is_symlink() for name in dirs):
            raise ValueError(f"cannot fingerprint linked directory under {directory}")
        for name in names:
            path = directory / name
            entries[path.relative_to(root).as_posix()] = contents(path)
    return digest(entries)


def raise_error(error: OSError) -> None:
    raise error


def git(*args: str) -> bytes:
    done = subprocess.run(
        ["git", "-C", str(paths.REPO), *args], capture_output=True, check=False
    )
    if done.returncode:
        raise ValueError(f"cannot inspect checkout: {os.fsdecode(done.stderr)}")
    return done.stdout


def clean(commit: str, owned: set[Path]) -> None:
    """Only untracked files from this transaction may differ from HEAD."""
    if not commit or os.fsdecode(git("rev-parse", "HEAD")).strip() != commit:
        raise ValueError("checkpoint requires a stable Git checkout")
    for line in git("status", "--porcelain=v1", "-z", "-uall").split(b"\0"):
        if line and (
            not line.startswith(b"?? ")
            or paths.REPO / os.fsdecode(line[3:]) not in owned
        ):
            raise ValueError(
                f"checkpoint requires a clean checkout: {os.fsdecode(line)}"
            )


def stage(name: str) -> str:
    """Charge shared or unfamiliar inputs to drafting. The client corpus is UI-only."""
    if name.startswith(STEPS) and name.endswith(".py"):
        step = Path(name).stem
        # Both mutation checks use the same generated scenario run.
        return "unmutated" if step == "generated" else step
    if name.startswith(
        ("client/", "data/client/", TOOLS + "client/", TOOLS + "ignite/script.py")
    ):
        return "ui"
    if name.startswith(
        (
            "tools/oracles/",
            TOOLS + "oracle",
            TOOLS + "forge",
            TOOLS + "xmage",
            "data/oracle-",
        )
    ):
        return "oracles"
    if name == "engine/crates/vellum_search/tests/all/batch.rs":
        return "fuzz"
    return "draft"


def toolchain() -> list[str]:
    return [
        subprocess.check_output([name, "--version"], cwd=paths.REPO, text=True)
        for name in ("rustc", "cargo", "rustfmt")
    ]


def oracle_inputs() -> str:
    """Fingerprint the installed builds and the actual Java classpath, not run logs."""
    from .. import oracles

    root = oracles.root()
    cp = root / "xmage-test.cp"
    try:
        java = oracles.java_home()
        jar = oracles.forge_jar()
    except oracles.StepFailed as error:
        raise ValueError(str(error)) from error
    dependencies = [
        java / "release",
        system.exe(java / "bin/java"),
        system.exe(java / "bin/javac"),
        jar,
        root / "forge/forge-gui/res",
        *(oracles.stamp_path(oracle) for oracle in oracles.ORACLES),
        cp,
        root / "xmage-test.cp.stamp",
    ]
    # The runner permits the two local build directories to be absent on a packed install.
    for item in cp.read_text(encoding="utf-8").strip().split(os.pathsep):
        path = Path(item)
        if not path.is_absolute():
            raise ValueError("invalid XMage classpath")
        if path.parent == root / "xmage/Mage.Tests/target" and not path.exists():
            continue
        dependencies.append(path)
    return digest({str(path): files(path) for path in dependencies})


def snapshot(sources: card.Sources, release: str) -> dict[str, str]:
    """Git's blob ids cover the clean checkout, including all tools and configuration.
    A missing external input gives its stage a fresh identity, never a reusable default.
    """
    groups: dict[str, dict[str, object]] = defaultdict(dict)
    for line in git("ls-tree", "-r", "-z", "HEAD").split(b"\0"):
        if not line:
            continue
        entry, raw = line.split(b"\t", 1)
        name = os.fsdecode(raw)
        if (
            name.startswith(("tools/tests/", "efficiency/", ".agents/"))
            or name == "data/efficiency-changes.json"
        ):
            continue
        group = stage(name)
        if group not in {
            "build",
            "render",
            "agree",
            "unmutated",
            "oracles",
            "ui",
            "fuzz",
        }:
            group = "draft"
        groups[group][name] = entry.decode()
    shared = groups["draft"]
    shared["runtime"] = (sys.version, platform.system(), platform.machine())
    shared["store"] = contents(sources.store)
    shared["escalations"] = contents(sources.escalations)
    shared["catalog"] = files(sources.cards)
    shared["phase_release"] = release or uuid.uuid4().hex
    for key, value in os.environ.items():
        # Cargo scheduling and diagnostic color do not change stage results.
        # Rust test threads and fuzz worker counts only affect scheduling.
        if key in (
            "CARGO_MAKEFLAGS",
            "CARGO_BUILD_JOBS",
            "CARGO_TERM_COLOR",
            "RUST_TEST_THREADS",
            "VELLUM_FUZZ_JOBS",
        ):
            continue
        if key.startswith(
            ("CARGO_", "RUST", "VELLUM_", "JAVA_", "JDK_", "MAVEN_", "RAYON_")
        ) or key in ("PATH", "LANG", "LC_ALL"):
            group = "draft"
            if key.startswith("VELLUM_CLIENT"):
                group = "ui"
            elif key.startswith("VELLUM_FUZZ"):
                group = "fuzz"
            elif key.startswith(("JAVA_", "JDK_", "MAVEN_", "VELLUM_ORACLE")):
                group = "oracles"
            groups[group]["env:" + key] = value
    try:
        shared["toolchain"] = toolchain()
    except (OSError, subprocess.CalledProcessError):
        shared["toolchain"] = uuid.uuid4().hex
    return {key: digest(value) for key, value in groups.items()}


def external(step: str, baseline: Path | None) -> str:
    try:
        if step == "oracles":
            return oracle_inputs()
        if step == "ui" and baseline is not None:
            override = os.environ.get("VELLUM_CLIENT_DATA")
            return digest(
                [contents(baseline), files(Path(override)) if override else None]
            )
    except (ValueError, OSError):
        return uuid.uuid4().hex
    return ""
