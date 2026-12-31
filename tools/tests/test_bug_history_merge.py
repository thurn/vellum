"""The repository's `.gitattributes` lets two branches that each add a `docs/bugs.md` entry
rebase onto each other with no conflict.

Every rules engine fix adds an entry at the top of the bug history. Before the file had a merge
attribute, the second of two such landings stopped at a rebase conflict, and the worker
resolved it by hand and ran the landing gate again. With git's union merge, rebasing a commit
that only rewrapped an entry then left both wrappings of its lines in the file."""

from __future__ import annotations

import shutil
import subprocess
from pathlib import Path

import pytest

from vellum_tools import merge_drivers

pytestmark: pytest.MarkDecorator = pytest.mark.usefixtures("isolated_git")

ROOT: Path = Path(__file__).resolve().parents[2]

HEADER: str = "# Bug history\n\nNewest first.\n\n"
OLD: str = "- **An old bug.**\n  Its guard.\n"


def git(repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["git", *args], cwd=repo, capture_output=True, text=True, check=False
    )


def entry(name: str) -> str:
    return f"- **Bug {name}.**\n  Guard {name}.\n\n"


def start(repo: Path, text: str) -> Path:
    """A repository on `staging` whose bug history holds `text`, with branch `one` out."""
    git(repo, "init", "-q", "-b", "staging")
    git(repo, "config", "user.email", "test@example.com")
    git(repo, "config", "user.name", "Test")
    shutil.copy(ROOT / ".gitattributes", repo / ".gitattributes")
    merge_drivers.install(repo, required=True)
    driver = Path("tools") / "src" / "vellum_tools"
    (repo / driver).mkdir(parents=True)
    for module in ("__init__", "bug_history_merge", "efficiency_merge", "oracle_lists"):
        shutil.copy(ROOT / driver / f"{module}.py", repo / driver)
    bugs = repo / "docs" / "bugs.md"
    bugs.parent.mkdir()
    bugs.write_text(text)
    git(repo, "add", ".")
    git(repo, "commit", "-q", "-m", "base")
    git(repo, "checkout", "-q", "-b", "one")
    return bugs


def test_two_new_entries_rebase_with_both_kept(tmp_path: Path) -> None:
    repo = tmp_path
    bugs = start(repo, HEADER + OLD)
    bugs.write_text(HEADER + entry("one") + OLD)
    git(repo, "commit", "-q", "-am", "one")
    git(repo, "checkout", "-q", "staging")
    bugs.write_text(HEADER + entry("two") + OLD)
    git(repo, "commit", "-q", "-am", "two")
    git(repo, "checkout", "-q", "one")

    rebase = git(repo, "rebase", "staging")

    assert rebase.returncode == 0, rebase.stdout + rebase.stderr
    kept = [line for line in bugs.read_text().splitlines() if line]
    expected = HEADER + entry("two") + entry("one") + OLD
    assert kept == [line for line in expected.splitlines() if line]


def test_a_rewrapped_entry_is_not_kept_twice(tmp_path: Path) -> None:
    repo = tmp_path
    narrow = "- One long entry that the\n  formatter wraps again.\n\n"
    wide = "- One long entry that\n  the formatter wraps again.\n\n"
    bugs = start(repo, HEADER + narrow + OLD)
    bugs.write_text(HEADER + wide + OLD)
    git(repo, "commit", "-q", "-am", "format")
    git(repo, "checkout", "-q", "staging")
    bugs.write_text(HEADER + entry("two") + narrow + OLD)
    git(repo, "commit", "-q", "-am", "two")
    git(repo, "checkout", "-q", "one")

    rebase = git(repo, "rebase", "staging")

    assert rebase.returncode == 0, rebase.stdout + rebase.stderr
    assert bugs.read_text() == HEADER + entry("two") + wide + OLD


def test_two_edits_of_one_entry_conflict(tmp_path: Path) -> None:
    repo = tmp_path
    bugs = start(repo, HEADER + OLD)
    bugs.write_text(HEADER + OLD.replace("Its", "One"))
    git(repo, "commit", "-q", "-am", "one")
    git(repo, "checkout", "-q", "staging")
    bugs.write_text(HEADER + OLD.replace("Its", "Two"))
    git(repo, "commit", "-q", "-am", "two")
    git(repo, "checkout", "-q", "one")

    assert git(repo, "rebase", "staging").returncode != 0
    assert "<<<<<<<" in bugs.read_text()
