"""additions_merge.py: what two changes add at one place of a Rust file is kept from both, and
every other conflict is left to whoever rebases."""

from __future__ import annotations

import shutil
import subprocess
from pathlib import Path

import pytest

from vellum_tools import additions_merge, capability_merge, merge_drivers

pytestmark: pytest.MarkDecorator = pytest.mark.usefixtures("isolated_git")

ROOT: Path = Path(__file__).resolve().parents[2]
FILE: str = "engine/crates/vellum_kernel/src/memos/memo.rs"

ENUM: str = "pub enum Memo {\n    /// The first.\n    First,\n%s}\n"
MATCH: str = (
    "fn kept(memo: Memo) -> bool {\n    match memo {\n        Memo::First\n%s"
    "        | Memo::Last => true,\n        Memo::Gone => false,\n    }\n}\n"
)
TABLE: str = "const NUMBERS: &[(Memo, u8)] = &[\n    (Memo::First, 7),\n%s];\n"
TESTS: str = "#[test]\nfn first() {\n    check(1);\n}\n%s"


def git(repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["git", *args], cwd=repo, capture_output=True, text=True, check=False
    )


def merged(
    path: Path, base: str, ours: str, theirs: str, file: str = FILE
) -> tuple[int, str]:
    """What Ignite's daemon gets when it replays `theirs` onto `ours`, which is on staging,
    and what a worker gets from `git rebase`, which must be the same."""
    git(path, "init", "-q", "-b", "staging")
    git(path, "config", "user.email", "test@example.com")
    git(path, "config", "user.name", "Test")
    for name in (
        ".gitattributes",
        "rustfmt.toml",
        "ignite/rustfmt.toml",
        additions_merge.SCRIPT,
        capability_merge.SCRIPT,
    ):
        (path / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(ROOT / name, path / name)
    merge_drivers.install(path)
    (path / file).parent.mkdir(parents=True, exist_ok=True)

    def commit(text: str) -> None:
        (path / file).write_text(text)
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
    result = done.returncode, git(path, "show", f"{tree}:{file}").stdout
    rebased = git(path, "rebase", "staging")
    assert rebased.returncode == result[0], rebased.stderr
    if result[0] == 0:
        assert (path / file).read_text() == result[1]
    return result


@pytest.mark.parametrize(
    ("around", "ours", "theirs"),
    [
        (ENUM, "    /// It's landed.\n    Landed(u8),\n", "    /// Mine.\n    Mine,\n"),
        (
            MATCH,
            "        | Memo::LandedWithAPatternTooLongForOneLine(_)\n",
            "        | Memo::AlsoWithAPatternTooLongForOneLine\n",
        ),
        (
            TESTS,
            "\n#[test]\nfn landed() {\n    check(2);\n}\n",
            "\n#[test]\nfn mine() {\n    let three = 3;\n    check(three);\n}\n",
        ),
    ],
)
def test_two_additions_at_one_place_are_both_kept(
    tmp_path: Path, around: str, ours: str, theirs: str
) -> None:
    assert merged(tmp_path, around % "", around % ours, around % theirs) == (
        0,
        around % (ours + theirs),
    )


def test_a_function_added_above_one_with_the_same_attribute(tmp_path: Path) -> None:
    """Git shows each addition from below its `#[test]` to the next one's."""
    landed = "#[test]\nfn landed() {\n    check(2);\n}\n\n"
    mine = "#[test]\nfn mine() {\n    check(3);\n}\n\n"
    base = TESTS % ""
    assert merged(tmp_path, base, landed + base, mine + base) == (
        0,
        landed + mine + base,
    )


def test_additions_to_a_count_are_numbered_in_turn(tmp_path: Path) -> None:
    landed = "    (Memo::Landed, 8),\n    (Memo::Second, 9),\n"
    assert merged(
        tmp_path, TABLE % "", TABLE % landed, TABLE % "    (Memo::Mine, 8),\n"
    ) == (0, TABLE % (landed + "    (Memo::Mine, 10),\n"))


def test_an_import_list_holds_what_either_side_added(tmp_path: Path) -> None:
    def source(*names: str) -> str:
        return f"use crate::memos::{{{', '.join(names)}}};\n\nfn after() {{}}\n"

    assert merged(
        tmp_path,
        source("Gone", "Link", "Memo"),
        source("Kinds", "Link", "Memo"),
        source("Gone", "Link", "Memo", "Zone"),
    ) == (0, source("Kinds", "Link", "Memo", "Zone"))


@pytest.mark.parametrize(
    ("base", "ours", "theirs"),
    [
        # An edited line.
        (ENUM % "    Old,\n", ENUM % "    Landed,\n", ENUM % "    Mine,\n"),
        # The same variant, added twice in different forms.
        (ENUM % "", ENUM % "    Added(u8),\n", ENUM % "    Added,\n"),
        # Statements, whose order matters.
        (
            "fn run() {\n    begin();\n}\n",
            "fn run() {\n    begin();\n    landed();\n}\n",
            "fn run() {\n    begin();\n    mine();\n}\n",
        ),
        (
            "fn run() {\n    begin();\n}\n",
            "fn run() {\n    begin();\n    if a {\n        landed();\n    }\n}\n",
            "fn run() {\n    begin();\n    if b {\n        mine();\n    }\n}\n",
        ),
        # One number in both additions that is no count.
        (
            TABLE % "",
            TABLE % "    (Memo::Landed, 3),\n",
            TABLE % "    (Memo::Mine, 3),\n",
        ),
        # Each side counted its own addition.
        (
            "const COUNT: usize = 1;\n\n" + ENUM % "",
            "const COUNT: usize = 2;\n\n" + ENUM % "    Landed,\n",
            "const COUNT: usize = 2;\n\n" + ENUM % "    Mine,\n",
        ),
    ],
)
def test_every_other_conflict_stays_one(
    tmp_path: Path, base: str, ours: str, theirs: str
) -> None:
    status, text = merged(tmp_path, base, ours, theirs)
    assert status == 1
    assert "<<<<<<<" in text


def test_a_merge_that_is_no_rust_stays_a_conflict(tmp_path: Path) -> None:
    status, text = merged(
        tmp_path,
        ENUM % "",
        ENUM % "    Landed,\n",
        ENUM % "    fn mine() {}\n",
    )
    assert status == 1
    assert "<<<<<<<" in text


@pytest.mark.parametrize(
    "file",
    [
        "client/crates/game_hud/src/prompts/bar/view.rs",
        "ignite/crates/ignite_daemon/src/checks/adapters.rs",
    ],
)
@pytest.mark.parametrize("edited", [False, True])
def test_the_client_and_ignite_merge_as_the_engine_does(
    tmp_path: Path, file: str, edited: bool
) -> None:
    arms = "fn kept(memo: Memo) -> u8 {\n    match memo {\n%s    }\n}\n"
    first = "        Memo::First => 1,\n"
    landed = "        Memo::Landed => 2,\n"
    mine = "        Memo::Mine => 3,\n"
    base = arms % first
    if edited:
        ours, theirs = (arms % first.replace("1", n) for n in ("4", "5"))
        assert merged(tmp_path, base, ours, theirs, file)[0] == 1
    else:
        assert merged(
            tmp_path, base, arms % (first + landed), arms % (first + mine), file
        ) == (0, arms % (first + landed + mine))


def counted(last: str, *variants: str) -> str:
    body = "".join(f"    {v},\n" for v in ("First", *variants))
    return (
        f"pub enum Kind {{\n{body}}}\n\nimpl Kind {{\n"
        f"    pub(super) const COUNT: usize = Self::{last} as usize + 1;\n}}\n"
    )


def test_a_count_names_the_variant_that_is_last_in_the_merged_enum(
    tmp_path: Path,
) -> None:
    assert merged(
        tmp_path,
        counted("First"),
        counted("Landed", "Landed"),
        counted("Mine", "Mine"),
    ) == (0, counted("Mine", "Landed", "Mine"))


def test_a_count_of_a_variant_that_would_not_be_last_stays_a_conflict(
    tmp_path: Path,
) -> None:
    base = "pub enum Kind {\n    First,\n    End,\n}\n"
    count = "\nconst COUNT: usize = Self::%s as usize + 1;\n"
    status, _ = merged(
        tmp_path,
        base + count % "End",
        base.replace("End,", "End,\n    Landed,") + count % "Landed",
        base.replace("First,", "First,\n    Mine,") + count % "Mine",
    )
    assert status == 1


def words(*names: str) -> str:
    body = "".join(f'    "{name}",\n' for name in names)
    return f"const NUMBERED: &[&str] = &[\n{body}];\n"


def test_words_on_their_own_lines_are_both_kept_in_turn(tmp_path: Path) -> None:
    old = ("choose-revealed-pile", "separate-revealed", "may-pay-either")
    assert merged(
        tmp_path,
        words(*old),
        words(*old, "landed-purpose", "second-purpose"),
        words(*old, "mine-purpose"),
    ) == (0, words(*old, "landed-purpose", "second-purpose", "mine-purpose"))


@pytest.mark.parametrize("theirs", ["added-by-both", "edited-here"])
def test_a_word_added_twice_or_edited_stays_a_conflict(
    tmp_path: Path, theirs: str
) -> None:
    old = ("choose-revealed-pile", "may-pay-either")
    if theirs == "added-by-both":
        ours = words(*old, theirs, "landed-purpose")
        other = words(*old, "mine-purpose", theirs)
    else:
        ours = words(old[0], "edited-there")
        other = words(old[0], theirs)
    assert merged(tmp_path, words(*old), ours, other)[0] == 1
