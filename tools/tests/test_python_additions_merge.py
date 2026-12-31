"""python_additions_merge.py: two additions to a Python wording list are both kept when each is
whole definitions or entries, and every other conflict is left to whoever rebases."""

from __future__ import annotations

import shutil
import subprocess
from pathlib import Path

import pytest

from vellum_tools import merge_drivers, python_additions_merge

pytestmark: pytest.MarkDecorator = pytest.mark.usefixtures("isolated_git")

ROOT: Path = Path(__file__).resolve().parents[2]
FILE: str = "tools/tests/test_card_text.py"

LIST: str = 'PHRASES = [\n    ("first", "one"),\n%s]\n'
DICT: str = 'WORDS = {\n    "first": 1,\n%s}\n'
CASES: str = (
    '@pytest.mark.parametrize(\n    "oracle",\n    [\n        "draw",\n%s    ],\n)\n'
    "def test_cases(oracle):\n    check(oracle)\n"
)
TESTS: str = "def test_first():\n    check(1)\n%s"
CLASS: str = (
    "class Phrases:\n    def test_first(self):\n        check(1)\n%s\n\n"
    'if __name__ == "__main__":\n    main()\n'
)


def test(name: str) -> str:
    return f"\n\ndef test_{name}():\n    check({name!r})\n"


def method(name: str) -> str:
    return f"\n    def test_{name}(self):\n        check({name!r})\n"


def entry(name: str) -> str:
    return f'    (\n        "{name}",\n        "two",\n    ),\n'


def git(repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["git", *args], cwd=repo, capture_output=True, text=True, check=False
    )


def merged(path: Path, base: str, ours: str, theirs: str) -> tuple[int, str]:
    """What `git merge-tree` makes of `theirs` on `ours`, as Ignite's daemon replays it."""
    git(path, "init", "-q", "-b", "staging")
    git(path, "config", "user.email", "test@example.com")
    git(path, "config", "user.name", "Test")
    for name in (
        ".gitattributes",
        python_additions_merge.SCRIPT,
        "tools/src/vellum_tools/additions_merge.py",
        "tools/src/vellum_tools/__init__.py",
    ):
        (path / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(ROOT / name, path / name)
    merge_drivers.install(path)
    (path / FILE).parent.mkdir(parents=True, exist_ok=True)

    def commit(text: str) -> None:
        (path / FILE).write_text(text)
        git(path, "add", ".")
        done = git(path, "commit", "-q", "-m", "a change")
        assert done.returncode == 0, done.stderr

    commit(base)
    git(path, "branch", "change")
    commit(ours)
    git(path, "checkout", "-q", "change")
    commit(theirs)
    options = ("--write-tree", "--name-only", "--no-messages", "--merge-base=change^")
    done = git(path, "merge-tree", *options, "staging", "change")
    tree = done.stdout.split("\n")[0]
    return done.returncode, git(path, "show", f"{tree}:{FILE}").stdout


@pytest.mark.parametrize(
    ("around", "ours", "theirs"),
    [
        (LIST, entry("landed"), entry("mine")),
        (DICT, '    "landed": 2,\n', '    # Mine.\n    "mine": 2,\n'),
        (CASES, '        "landed",\n', '        "mine",\n'),
        (TESTS, test("landed"), test("mine")),
        (CLASS, method("landed"), method("mine")),
    ],
    ids=["list", "dict", "parametrize", "tests", "methods"],
)
def test_two_additions_at_one_place_are_both_kept(
    tmp_path: Path, around: str, ours: str, theirs: str
) -> None:
    assert merged(tmp_path, around % "", around % ours, around % theirs) == (
        0,
        around % (ours + theirs),
    )


@pytest.mark.parametrize(
    ("base", "ours", "theirs"),
    [
        # A line of the last function beside a new function, in either order.
        (TESTS % "", TESTS % "    check(2)\n", TESTS % test("mine")),
        (TESTS % "", TESTS % test("landed"), TESTS % "    check(2)\n"),
        # A method beside a new class, which would move into it.
        (
            CLASS % "",
            CLASS % "\n\nclass Other:\n    def test_other(self):\n        check(2)\n",
            CLASS % method("mine"),
        ),
        # One name, key or entry added by both.
        (TESTS % "", TESTS % test("same"), TESTS % test("same").replace("'", '"2')),
        (DICT % "", DICT % '    "same": 2,\n', DICT % '    "same": 3,\n'),
        (LIST % "", LIST % entry("a"), LIST % (entry("a") + entry("b"))),
        # Statements, whose order matters.
        (TESTS % "", TESTS % "    values = [2]\n", TESTS % "    values = [3]\n"),
        # An edited entry.
        (DICT % '    "old": 2,\n', DICT % '    "old": 3,\n', DICT % '    "old": 4,\n'),
    ],
)
def test_everything_else_stays_a_conflict(
    tmp_path: Path, base: str, ours: str, theirs: str
) -> None:
    status, text = merged(tmp_path, base, ours, theirs)
    assert status == 1, text


def test_one_name_added_at_two_places_is_a_conflict(tmp_path: Path) -> None:
    """Git's text merge is clean, and the second function would replace the first."""
    base = TESTS % (test("middle") + test("last"))
    ours = TESTS % (test("same") + test("middle") + test("last"))
    theirs = base + test("same")
    assert merged(tmp_path, base, ours, theirs)[0] == 1
