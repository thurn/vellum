"""efficiency_merge.py: the merge driver that keeps both sides' new entries of a JSON list."""

from __future__ import annotations

import json
import shlex
import subprocess
import sys
from pathlib import Path

import pytest

from vellum_tools import efficiency_merge


def text(*labels: str) -> str:
    return json.dumps([{"label": label} for label in labels], indent=2) + "\n"


def git(repo: Path, *args: str) -> str:
    return subprocess.run(
        ["git", *args], cwd=repo, capture_output=True, text=True, check=True
    ).stdout


def test_both_sides_appending_keeps_both_in_order() -> None:
    merged = efficiency_merge.merge(text("a"), text("a", "b"), text("a", "c"))
    assert merged == text("a", "b", "c")


def test_the_same_entry_added_on_both_sides_is_kept_once() -> None:
    merged = efficiency_merge.merge(text("a"), text("a", "b"), text("a", "b", "c"))
    assert merged == text("a", "b", "c")


def test_one_side_editing_an_entry_keeps_the_edit_and_the_other_append() -> None:
    merged = efficiency_merge.merge(text("a"), text("a2"), text("a", "c"))
    assert merged == text("a2", "c")


def test_one_side_editing_the_first_entry_keeps_the_other_prepend() -> None:
    merged = efficiency_merge.merge(
        text("a", "b"), text("a2", "b"), text("c", "a", "b")
    )
    assert merged == text("c", "a2", "b")


def test_insertions_keep_their_positions_and_shared_additions_appear_once() -> None:
    merged = efficiency_merge.merge(
        text("a", "b", "c"),
        text("front", "a", "middle", "b", "c", "tail"),
        text("a", "b", "middle", "c", "end"),
    )
    assert merged == text("front", "a", "middle", "b", "c", "tail", "end")


def test_the_same_edit_with_two_appends_keeps_both_appends() -> None:
    merged = efficiency_merge.merge(text("a"), text("a2", "b"), text("a2", "c"))
    assert merged == text("a2", "b", "c")


def test_different_edits_to_one_entry_conflict() -> None:
    with pytest.raises(efficiency_merge.Conflict):
        efficiency_merge.merge(text("a"), text("a1"), text("a2"))


def test_both_sides_removing_and_editing_different_entries_keeps_every_change() -> None:
    """Two card batches each drop the gap entries that their own change closed."""
    merged = efficiency_merge.merge(
        text("a", "b", "c", "d", "e"),
        text("a", "c", "d", "e", "mine"),
        text("a", "b", "c2", "e"),
    )
    assert merged == text("a", "c2", "e", "mine")


def test_one_side_removing_what_the_other_edits_conflicts() -> None:
    with pytest.raises(efficiency_merge.Conflict):
        efficiency_merge.merge(text("a", "b"), text("b"), text("a2", "b"))


def table(**entries: str) -> str:
    return json.dumps(entries, indent=2, ensure_ascii=False) + "\n"


def test_an_object_keeps_the_keys_that_both_sides_add_edit_and_remove() -> None:
    merged = efficiency_merge.merge(
        table(a="1", b="1", c="1"),
        table(a="2", b="1", c="1", mine="‘x’"),
        table(a="1", c="1", other="y"),
    )
    assert merged == table(a="2", c="1", mine="‘x’", other="y")


def test_keys_that_were_sorted_stay_sorted() -> None:
    """`data/rulings-ledger.json` is written with its cards in sorted order."""
    merged = efficiency_merge.merge(
        table(a="1"), table(a="1", c="1"), table(a="1", b="1")
    )
    assert merged == table(a="1", b="1", c="1")


def test_different_edits_to_one_key_conflict() -> None:
    with pytest.raises(efficiency_merge.Conflict):
        efficiency_merge.merge(table(a="1"), table(a="2"), table(a="3"))


def reads(**entries: list[str]) -> str:
    return json.dumps({"reads": entries}, indent=2) + "\n"


def test_entries_added_to_the_record_of_reads_are_all_kept() -> None:
    """`data/pytest-reads.json` holds its entries under one key, each a sorted list of paths. Two
    changes add an entry, and also add a path to an entry that was there."""
    merged = efficiency_merge.merge(
        reads(b=["p", "q"]),
        reads(a=["x"], b=["p", "q", "r"], d=["m"]),
        reads(b=["a", "p"], c=["y"], d=["n"]),
    )
    assert merged == reads(a=["x"], b=["a", "p", "r"], c=["y"], d=["m", "n"])


def tokens(*names: str) -> str:
    """The shape of `data/unprinted-tokens.json`: a list of records under one key."""
    records = [{"makers": [name], "record": {"name": name}} for name in names]
    return json.dumps({"unprinted": records, "colors": {}}, indent=2) + "\n"


def test_two_changes_that_each_add_a_token_keep_both() -> None:
    merged = efficiency_merge.merge(
        tokens("a"), tokens("a", "mine"), tokens("a", "other")
    )
    assert merged == tokens("a", "mine", "other")


def test_two_changes_to_one_token_record_conflict() -> None:
    with pytest.raises(efficiency_merge.Conflict):
        efficiency_merge.merge(tokens("a"), tokens("mine"), tokens("other"))


def test_different_edits_to_lists_that_are_not_sorted_conflict() -> None:
    with pytest.raises(efficiency_merge.Conflict):
        efficiency_merge.merge(reads(a=["b"]), reads(a=["b", "a"]), reads(a=["c"]))


def test_a_side_that_is_not_json_conflicts_with_markers(tmp_path: Path) -> None:
    base, ours, theirs = (tmp_path / n for n in ("base", "ours", "theirs"))
    base.write_text(text("a"))
    ours.write_text("[\n<<<<\n")
    theirs.write_text(text("a", "c"))
    assert efficiency_merge.main([str(base), str(ours), str(theirs)]) == 1


@pytest.mark.parametrize(
    "base, one, two, both",
    [
        (text("a"), text("a", "one"), text("a", "two"), text("a", "two", "one")),
        (text("a"), text("one", "a"), text("two", "a"), text("two", "one", "a")),
        (text("a", "b"), text("one", "a", "b1"), text("two", "a", "b2"), None),
        (
            reads(a=["x"]),
            reads(a=["x"], one=["y"]),
            reads(a=["x"], two=["z"]),
            reads(a=["x"], one=["y"], two=["z"]),
        ),
    ],
    ids=["append", "prepend", "divergent-edit", "reads"],
)
@pytest.mark.usefixtures("isolated_git")
def test_rebase_merges_independent_additions_and_stops_on_divergent_edits(
    tmp_path: Path, base: str, one: str, two: str, both: str | None
) -> None:
    """Git runs the driver on two branches that edit the same JSON file."""
    repo = tmp_path
    git(repo, "init", "-q", "-b", "staging")
    git(repo, "config", "user.email", "test@example.com")
    git(repo, "config", "user.name", "Test")
    (repo / ".gitattributes").write_text("log.json merge=efficiency-changes\n")
    script = Path(efficiency_merge.__file__)
    git(
        repo,
        "config",
        "merge.efficiency-changes.driver",
        shlex.join([Path(sys.executable).as_posix(), script.as_posix()])
        + " %O %A %B %P",
    )
    target = repo / "log.json"
    target.write_text(base)
    git(repo, "add", ".")
    git(repo, "commit", "-q", "-m", "base")
    git(repo, "checkout", "-q", "-b", "one")
    target.write_text(one)
    git(repo, "commit", "-q", "-am", "one")
    git(repo, "checkout", "-q", "staging")
    target.write_text(two)
    git(repo, "commit", "-q", "-am", "two")
    git(repo, "checkout", "-q", "one")
    if both is None:
        with pytest.raises(subprocess.CalledProcessError) as failed:
            git(repo, "rebase", "-q", "staging")
        assert "efficiency-changes: both sides changed" in failed.value.stderr
        assert git(repo, "diff", "--name-only", "--diff-filter=U") == "log.json\n"
        assert "<<<<<<<" in target.read_text()
        return
    git(repo, "rebase", "-q", "staging")
    assert target.read_text() == both
