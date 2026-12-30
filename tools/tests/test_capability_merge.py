"""capability_merge.py: two changes that each add a kernel capability merge with both kept, and
the one that is already on the branch keeps its number."""

from __future__ import annotations

import json
import shutil
import subprocess
from pathlib import Path

import pytest

from vellum_tools import capability_merge, efficiency_merge, merge_drivers

pytestmark: pytest.MarkDecorator = pytest.mark.usefixtures("isolated_git")

ROOT: Path = Path(__file__).resolve().parents[2]
CAPABILITY: str = "engine/crates/vellum_kernel/src/table/capability.rs"
LEDGER: str = "data/rulings-ledger.json"

FIRST: str = "        /// The first.\n        First = 0,\n"
LAST: str = "        /// The last, see\n        /// [`Amount`].\n        Last = 1,\n"


def variant(name: str, number: int) -> str:
    return f"        /// Keeps {name}.\n        {name} = {number},\n"


def source(*body: str, tail: str = "") -> str:
    return (
        "bit_kinds! {\n    /// Kinds.\n    pub enum Capability {\n"
        + "".join(body)
        + "    }\n    numbers below 192;\n}\n\nfn after() {}\n"
        + tail
    )


BASE: str = source(FIRST, LAST)


def git(repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["git", *args], cwd=repo, capture_output=True, text=True, check=False
    )


class Repo:
    """A repository with this one's `.gitattributes` and merge drivers, whose branch `change`
    is to be rebased onto `staging`."""

    def __init__(self, path: Path, file: str, base: str) -> None:
        self.path = path
        self.file = file
        git(path, "init", "-q", "-b", "staging")
        git(path, "config", "user.email", "test@example.com")
        git(path, "config", "user.name", "Test")
        for name in (
            ".gitattributes",
            capability_merge.SCRIPT,
            efficiency_merge.SCRIPT,
            capability_merge.SET_FILE,
            # The efficiency driver imports it from its own folder.
            "tools/src/vellum_tools/oracle_lists.py",
        ):
            (path / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(ROOT / name, path / name)
        merge_drivers.install(path)
        (path / file).parent.mkdir(parents=True, exist_ok=True)
        self.commit(base)
        git(path, "branch", "change")

    def commit(self, text: str) -> None:
        (self.path / self.file).write_text(text)
        git(self.path, "add", ".")
        done = git(self.path, "commit", "-q", "-m", "a change")
        assert done.returncode == 0, done.stderr

    def branches(self, staging: str, *change: str) -> None:
        self.commit(staging)
        git(self.path, "checkout", "-q", "change")
        for text in change:
            self.commit(text)

    def merge_tree(self) -> tuple[int, str]:
        """What Ignite's daemon runs to rebase the one commit of `change`."""
        done = git(
            self.path,
            "merge-tree",
            "--write-tree",
            "--name-only",
            "--no-messages",
            "--merge-base=change^",
            "staging",
            "change",
        )
        tree = done.stdout.split("\n")[0]
        return done.returncode, git(self.path, "show", f"{tree}:{self.file}").stdout

    def rebase(self) -> tuple[int, str]:
        done = git(self.path, "rebase", "staging")
        return done.returncode, (self.path / self.file).read_text()


@pytest.fixture
def repo(tmp_path: Path) -> Repo:
    return Repo(tmp_path, CAPABILITY, BASE)


def assert_merges(repo: Repo, expected: str) -> None:
    assert repo.merge_tree() == (0, expected)
    assert repo.rebase() == (0, expected)


def assert_conflicts(repo: Repo) -> None:
    for status, text in (repo.merge_tree(), repo.rebase()):
        assert status == 1
        assert "<<<<<<<" in text


def test_the_added_capability_already_on_staging_keeps_its_number(repo: Repo) -> None:
    repo.branches(
        source(FIRST, LAST, variant("Landed", 2)),
        source(FIRST, LAST, variant("Rebased", 2), variant("Second", 3)),
    )
    assert_merges(
        repo,
        source(
            FIRST,
            LAST,
            variant("Landed", 2),
            variant("Rebased", 4),
            variant("Second", 3),
        ),
    )


def test_one_number_taken_at_two_places_that_merge_as_text(repo: Repo) -> None:
    """Git's text merge accepts these two additions, and the enum would not compile."""
    repo.branches(
        source(FIRST, LAST, variant("Landed", 2)),
        source(variant("Rebased", 2), FIRST, LAST),
    )
    assert_merges(
        repo, source(variant("Rebased", 3), FIRST, LAST, variant("Landed", 2))
    )


def test_renumbering_skips_numbers_in_the_destinations_other_files(repo: Repo) -> None:
    # Only staging has the prefix files. The merge-tree call runs with `change` checked out.
    for file, name, number in zip(
        capability_merge.PREFIX_FILES, ("Opening", "Following"), (3, 4), strict=True
    ):
        path = repo.path / file
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(variant(name, number), encoding="utf-8")
    repo.branches(
        source(FIRST, LAST, variant("Landed", 2)),
        source(FIRST, LAST, variant("Rebased", 2), variant("AlsoRebased", 3)),
    )
    expected = source(
        FIRST,
        LAST,
        variant("Landed", 2),
        variant("Rebased", 5),
        variant("AlsoRebased", 6),
    )
    git_version = git(repo.path, "--version").stdout.split()[2].split(".")
    # Git 2.44 added the destination label for merges with no checkout.
    if tuple(map(int, git_version[:2])) >= (2, 44):
        assert repo.merge_tree() == (0, expected)
    assert repo.rebase() == (0, expected)


def test_a_number_past_the_limit_becomes_the_highest_free_one(repo: Repo) -> None:
    (repo.path / capability_merge.SET_FILE).write_text("const WORDS: u32 = 1;\n")
    taken = variant("Taken", 62)
    repo.commit(source(FIRST, LAST, taken))
    git(repo.path, "branch", "-f", "change")
    repo.branches(
        source(FIRST, LAST, taken, variant("Landed", 63)),
        source(FIRST, LAST, taken, variant("Rebased", 63)),
    )
    assert_merges(
        repo,
        source(
            FIRST,
            LAST,
            taken,
            variant("Landed", 63),
            variant("Rebased", 61),
        ),
    )


def test_no_free_number_below_the_limit_conflicts(repo: Repo) -> None:
    (repo.path / capability_merge.SET_FILE).write_text("const WORDS: u32 = 1;\n")
    full = [variant(f"Kept{number}", number) for number in range(2, 63)]
    repo.commit(source(FIRST, LAST, *full))
    git(repo.path, "branch", "-f", "change")
    repo.branches(
        source(FIRST, LAST, *full, variant("Landed", 63)),
        source(FIRST, LAST, *full, variant("Rebased", 63)),
    )
    done = git(repo.path, "rebase", "staging")
    assert done.returncode == 1
    assert "every capability number below 64 is taken" in done.stderr


def test_changes_outside_the_enum_merge_as_text(repo: Repo) -> None:
    repo.branches(
        "// staging\n" + source(FIRST, LAST, variant("Landed", 2)),
        source(FIRST, LAST, variant("Rebased", 2), tail="fn added() {}\n"),
    )
    assert_merges(
        repo,
        "// staging\n"
        + source(
            FIRST,
            LAST,
            variant("Landed", 2),
            variant("Rebased", 3),
            tail="fn added() {}\n",
        ),
    )


def test_a_second_commit_follows_the_number_its_first_was_given(repo: Repo) -> None:
    one, two = variant("One", 2), variant("Two", 3)
    repo.branches(
        source(FIRST, LAST, variant("Landed", 2)),
        source(FIRST, LAST, one),
        source(FIRST, LAST, one, two),
    )
    assert repo.rebase() == (
        0,
        source(FIRST, LAST, variant("Landed", 2), variant("One", 3), variant("Two", 4)),
    )


REWORDED: str = LAST.replace("The last", "Reworded")


@pytest.mark.parametrize("by_staging", [True, False])
def test_a_comment_edited_on_one_side_takes_that_sides_text(
    repo: Repo, by_staging: bool
) -> None:
    edited = source(FIRST, REWORDED)
    added = source(FIRST, LAST, variant("Added", 2))
    repo.branches(*((edited, added) if by_staging else (added, edited)))
    assert_merges(repo, source(FIRST, REWORDED, variant("Added", 2)))


@pytest.mark.parametrize(
    "last", ["", LAST.replace("The last", "Removed"), LAST.replace("= 1", "= 9")]
)
def test_a_variant_removed_or_changed_on_both_sides_conflicts(
    repo: Repo, last: str
) -> None:
    repo.branches(
        source(FIRST, REWORDED, variant("Landed", 2)),
        source(FIRST, last, variant("Other", 2)),
    )
    assert_conflicts(repo)


@pytest.mark.parametrize("theirs", [LAST, REWORDED])
def test_a_variant_moved_to_another_file_stays_out_unless_the_change_edits_it(
    repo: Repo, theirs: str
) -> None:
    repo.branches(
        source(FIRST, variant("Landed", 2)),
        source(FIRST, theirs, variant("Added", 2)),
    )
    if theirs == LAST:
        assert_merges(repo, source(FIRST, variant("Landed", 2), variant("Added", 3)))
    else:
        assert_conflicts(repo)


def test_different_edits_outside_the_enum_conflict(repo: Repo) -> None:
    repo.branches(
        source(FIRST, LAST, variant("Landed", 2), tail="fn one() {}\n"),
        source(FIRST, LAST, variant("Rebased", 2), tail="fn two() {}\n"),
    )
    assert_conflicts(repo)


def test_the_driver_reads_the_kernels_own_file(tmp_path: Path) -> None:
    text = (ROOT / CAPABILITY).read_text()
    head, body, tail = capability_merge.split(text)
    numbers = [int(v[2]) for v in capability_merge.VARIANT.findall(body)]
    repo = Repo(tmp_path, CAPABILITY, text)
    words = capability_merge.WORDS.search(
        (ROOT / capability_merge.SET_FILE).read_text()
    )
    assert words
    limit = int(words[1]) * 64
    second, first = sorted(set(range(limit)) - set(numbers))[-2:]
    repo.branches(
        head + body + variant("Landed", first) + tail,
        head + body + variant("Rebased", first) + tail,
    )
    assert_merges(
        repo,
        head + body + variant("Landed", first) + variant("Rebased", second) + tail,
    )


def test_two_cards_added_to_the_rulings_ledger_merge(tmp_path: Path) -> None:
    def ledger(*cards: str) -> str:
        rulings = {card: [{"hash": card, "untestable": "‘x’"}] for card in cards}
        return json.dumps(rulings, indent=2, ensure_ascii=False) + "\n"

    repo = Repo(tmp_path, LEDGER, ledger("A", "D"))
    repo.branches(ledger("A", "C", "D"), ledger("A", "B", "D"))
    assert_merges(repo, ledger("A", "B", "C", "D"))
