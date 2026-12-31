"""Names the repository's git merge drivers in its config, so that git uses them.

Each driver merges data files that concurrent changes edit at the same place, where git's
text merge would stop on a conflict: `efficiency_merge.py` for the JSON lists that changes
add entries to, `capability_merge.py` for the kernel's numbered list of capabilities, and
`additions_merge.py` for what two changes add at one place of the other Rust files, and
`python_additions_merge.py` for the same in the Python lists of card wording.
`bug_history_merge.py` merges the entries of `docs/bugs.md`.
.gitattributes names the driver of each file. Git ignores the `merge=` attribute of a
driver its config does not name and merges the file as text, so a machine where `vl` never
ran merges as before. A cloud container's session start runs this module by itself
(`python3 -m vellum_tools.merge_drivers`), because no `vl` command may run there before the
first rebase.
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

from vellum_tools import (
    additions_merge,
    bug_history_merge,
    capability_merge,
    efficiency_merge,
    python_additions_merge,
)

# Each driver's name in .gitattributes, its description and its script from the worktree's
# top folder, where git runs merge drivers.
DRIVERS: tuple[tuple[str, str, str], ...] = (
    (
        efficiency_merge.NAME,
        "JSON lists that changes add to (efficiency_merge.py)",
        efficiency_merge.SCRIPT,
    ),
    (
        capability_merge.NAME,
        "The kernel's numbered capabilities (capability_merge.py)",
        capability_merge.SCRIPT,
    ),
    (
        additions_merge.NAME,
        "What two changes add at one place of a Rust file (additions_merge.py)",
        additions_merge.SCRIPT,
    ),
    (
        python_additions_merge.NAME,
        "What two changes add to a Python wording list (python_additions_merge.py)",
        python_additions_merge.SCRIPT,
    ),
    (
        bug_history_merge.NAME,
        "The entries of the bug history (bug_history_merge.py)",
        bug_history_merge.SCRIPT,
    ),
)


def install(repo: Path, *, required: bool = False) -> None:
    """Names each driver in `repo`'s git config, which every worktree of it shares, unless
    it is there already."""
    python = "python" if sys.platform == "win32" else "python3"

    def git(*args: str, check: bool = False) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            ["git", "config", "--local", *args],
            cwd=repo,
            capture_output=True,
            text=True,
            check=check,
        )

    for name, description, script in DRIVERS:
        key = f"merge.{name}.driver"
        destination = " %X" if name == capability_merge.NAME else ""
        driver = f"{python} {script} %O %A %B %P{destination}"
        if git("--get", key).stdout.strip() == driver:
            continue
        git(f"merge.{name}.name", description, check=required)
        git(key, driver, check=required)


if __name__ == "__main__":
    try:
        install(Path(__file__).resolve().parents[3], required=True)
    except subprocess.CalledProcessError as error:
        sys.exit(error.stderr.strip() or str(error))
