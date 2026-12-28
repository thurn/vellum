"""Run the rules-only determinism policy on the selected workspace packages."""

from __future__ import annotations

import os
import subprocess
from pathlib import Path

from . import graph, manifest


def lint(
    root: Path, packages: list[str], config: Path
) -> subprocess.CompletedProcess[str]:
    if not config.is_file():
        raise ValueError(f"{config}: missing rules Clippy configuration")
    selection = [arg for package in packages for arg in ("-p", package)]
    return subprocess.run(
        ["cargo", "clippy", "--locked", "--all-targets", "--all-features", *selection],
        cwd=root,
        env={**os.environ, "CLIPPY_CONF_DIR": str(config.parent)},
        capture_output=True,
        text=True,
        check=False,
    )


def check(root: Path) -> list[str]:
    """Validate declarations and review opaque dependencies before running Clippy."""
    root = root.resolve()
    try:
        policy = graph.Policy(reviewed=graph.reviews(root))
        packages = [
            manifest.package_name(module.id, "rules")
            for module in manifest.discover(root / "modules")
            if "rules" in module.roles
        ]
        if not packages:
            return []
        lock = graph.lock_packages(manifest.table(root / "Cargo.lock"))
        graph.check_rules_reviews(root, graph.read_metadata(root), lock, policy)
        result = lint(root, packages, root / "modules/clippy.toml")
    except (KeyError, OSError, ValueError, subprocess.CalledProcessError) as error:
        return [str(error)]
    if result.returncode:
        return [
            result.stderr.strip() or f"rules Clippy exited with {result.returncode}"
        ]
    return []
