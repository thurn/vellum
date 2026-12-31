import ast
import gzip
import json
import re
import shutil
import subprocess
import tomllib
from collections.abc import Callable
from pathlib import Path, PurePosixPath
from unittest.mock import Mock

import pytest

from vellum_tools import (
    citations,
    conventions,
    file_length,
    paths,
    rulings,
    scryfall,
)
from vellum_tools.ignite import rules

REPO: Path = Path(__file__).resolve().parents[2]
RELEASE_TEXT = """Contents
601. Casting Spells
Glossary

601. Casting Spells

601.2. Casting a spell.

601.2a Propose the spell.

Glossary
"""
LINK = "https://yawgatog.com/resources/magic-rules/#"
KERNEL = "engine/crates/vellum_kernel/src"
RULES = "engine/crates/vellum_rules/src"


def write(root: Path, rel: str, text: str) -> None:
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="\n")


def repository(tmp_path: Path) -> Path:
    root = tmp_path / "repo"
    root.mkdir()
    subprocess.run(["git", "init", "--quiet", str(root)], check=True)
    return root


def outcome(name: str, root: Path) -> dict[str, object]:
    [check] = [c for c in rules.CHECKS if c.name == name]
    return rules.result(check, root)


def passes(name: str, root: Path) -> bool:
    return outcome(name, root)["outcome"] == "pass"


def fails_at(name: str, root: Path, where: str) -> None:
    result = outcome(name, root)
    assert result["outcome"] == "fail", result
    assert result.get("at") == where, result


def pin_rules(root: Path, cached: bool = True) -> None:
    (root / "data").mkdir(exist_ok=True)
    citations.pin(root, citations.Version("2026-11-06", "http://127.0.0.1:9/rules.txt"))
    if cached:
        write(paths.cache_root(), "rules/2026-11-06.txt", RELEASE_TEXT)


def test_commit_subjects_are_conventional_and_short(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = repository(tmp_path)

    def commit(subject: str, root: Path = root) -> None:
        write(root, "a.txt", subject)
        subprocess.run(["git", "-C", str(root), "add", "."], check=True)
        subprocess.run(
            ["git", "-C", str(root), "-c", "user.name=t", "-c", "user.email=t@t"]
            + ["commit", "--quiet", "-m", subject],
            check=True,
        )

    commit("chore: start")
    base = subprocess.run(
        ["git", "-C", str(root), "rev-parse", "HEAD"], capture_output=True, text=True
    ).stdout.strip()
    monkeypatch.setenv("IGNITE_BASE", base)
    commit("feat: mulligan decisions")
    assert passes("commit-subject", root)
    commit("Fixed the thing")
    commit("fix: " + "x" * 60)
    result = outcome("commit-subject", root)
    assert result["outcome"] == "fail"
    message = str(result["message"])
    assert "not a Conventional Commit" in message and "over 60 characters" in message


def test_the_commit_check_lists_a_digest_of_the_subjects_it_reads(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root: Path = repository(tmp_path)

    def commit(subject: str) -> str:
        write(root, "a.txt", subject)
        subprocess.run(["git", "-C", str(root), "add", "."], check=True)
        subprocess.run(
            ["git", "-C", str(root), "-c", "user.name=t", "-c", "user.email=t@t"]
            + ["commit", "--quiet", "-m", subject],
            check=True,
        )
        return subprocess.run(
            ["git", "-C", str(root), "rev-parse", "HEAD"],
            capture_output=True,
            text=True,
        ).stdout.strip()

    def digest() -> object:
        return rules.listing("commit", root)[0]["digest"]

    monkeypatch.setenv("IGNITE_BASE", commit("chore: start"))
    commit("feat: one")
    first = digest()
    assert digest() == first, "the same subjects give the same digest"
    commit("Fixed the thing")
    assert digest() != first, "a new subject is a new input"
    monkeypatch.delenv("IGNITE_BASE")
    assert digest() != digest(), "with no base, no listing shares a digest"


def test_a_commit_check_with_no_base_is_incomplete(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.delenv("IGNITE_BASE", raising=False)
    assert outcome("commit-subject", repository(tmp_path))["outcome"] == "incomplete"


def test_conflict_markers_are_found_in_source_and_in_markdown_separately(
    tmp_path: Path,
) -> None:
    root = repository(tmp_path)
    write(root, "a.rs", "fn main() {}\n")
    write(root, "docs/a.md", "# Title\n")
    assert passes("conflict-markers", root) and passes(
        "markdown-conflict-markers", root
    )
    write(root, "src/b.rs", "fn a() {}\n<<<<<<< HEAD\nfn b() {}\n")
    fails_at("conflict-markers", root, "src/b.rs:2")
    assert passes("markdown-conflict-markers", root)
    write(root, "docs/c.md", "text\n>>>>>>> main\n")
    fails_at("markdown-conflict-markers", root, "docs/c.md:2")


def test_the_bug_history_refuses_a_repeated_or_cut_off_entry(tmp_path: Path) -> None:
    root = repository(tmp_path)
    first = "- A card did nothing\n  at all. Guard: a test.\n"
    second = "- A card did something else.\n"
    write(root, "docs/bugs.md", f"# Bug history\n\n{first}\n{second}")
    assert passes("bug-history", root)
    # Wrapping is ignored: the copy is the same entry on one line.
    copy = "- A card did nothing at all. Guard: a test.\n"
    write(root, "docs/bugs.md", f"# Bug history\n\n{first}\n{copy}")
    fails_at("bug-history", root, "docs/bugs.md:3")
    cut = "- A card did nothing\n  at all. Guard:\n"
    write(root, "docs/bugs.md", f"# Bug history\n\n{second}\n{cut}{first}")
    fails_at("bug-history", root, "docs/bugs.md:5")


def test_file_length_holds_a_tree_to_its_allowlist(tmp_path: Path) -> None:
    root = repository(tmp_path)
    write(root, "data/file-length-allowlist.json", "{}")
    write(root, "tools/src/a.py", "x\n" * 800)
    assert passes("file-length", root)
    write(root, "tools/src/b.py", "x\n" * 861)
    assert outcome("file-length", root)["outcome"] == "fail"


def test_card_names_stay_out_of_generic_code(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = repository(tmp_path)
    allowlist = "data/card-names-allowlist.json"
    write(root, allowlist, '{"names": {}, "mechanics": []}')
    scan_mechanics = Mock(wraps=rules.card_names.rust_sources)
    monkeypatch.setattr(rules.card_names, "rust_sources", scan_mechanics)
    write(root, f"{KERNEL}/a.rs", "// Counts permanents.\n")
    assert passes("card-names", root)
    scan_mechanics.assert_not_called()
    mechanic = "engine/crates/vellum_example/src/lib.rs"
    write(root, mechanic, "pub enum Rule { Special }\n")
    write(root, allowlist, '{"names": {}, "mechanics": ["Rule::Special"]}')
    assert passes("card-names", root)
    (root / mechanic).unlink()
    assert "Rule::Special: gone" in str(outcome("card-names", root)["message"])
    write(root, allowlist, '{"names": {}, "mechanics": []}')
    write(root, f"{KERNEL}/b.rs", 'fn f() { let _ = "Thieving Skydiver"; }\n')
    assert outcome("card-names", root)["outcome"] == "fail"


def test_a_word_that_is_also_a_card_stays_out_of_the_card_names_check(
    tmp_path: Path,
) -> None:
    root = repository(tmp_path)
    write(root, "data/card-names-allowlist.json", '{"names": {}, "mechanics": []}')
    write(root, f"{KERNEL}/a.rs", 'fn f() { let _ = "Remove a charge counter"; }\n')
    write(root, "tools/src/vellum_tools/a.py", 'VERBS = ("Remove", "Regenerate")\n')
    assert passes("card-names", root)


def test_rules_code_keeps_to_two_players_the_board_and_pushes(tmp_path: Path) -> None:
    root = repository(tmp_path)
    write(root, f"{RULES}/a.rs", "fn a(s: &State) { s.opponents_of(p); }\n")
    for name in ("two-player", "board-door", "discarded-push"):
        assert passes(name, root), name
    write(root, f"{RULES}/b.rs", "use k::two_player;\n")
    fails_at("two-player", root, f"{RULES}/b.rs:1")
    write(root, f"{RULES}/c.rs", "fn c(s: &State) { s.board(); }\n")
    assert outcome("board-door", root)["outcome"] == "fail"
    write(root, f"{RULES}/d.rs", "fn d(q: &mut Queue) {\n    let _ = q.push(1);\n}\n")
    fails_at("discarded-push", root, f"{RULES}/d.rs:2")


def test_code_does_not_cite_a_planning_document(tmp_path: Path) -> None:
    root = repository(tmp_path)
    write(root, "tools/src/a.py", "# Nothing here.\n")
    assert passes("plan-references", root)
    write(root, "tools/src/b.py", "# See plan K16.\n")
    fails_at("plan-references", root, "tools/src/b.py:1")


def test_per_file_checks_scan_what_a_landing_changes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    root: Path = repository(tmp_path)

    def commit() -> str:
        subprocess.run(["git", "-C", str(root), "add", "-A"], check=True)
        subprocess.run(
            ["git", "-C", str(root), "-c", "user.name=t", "-c", "user.email=t@t"]
            + ["commit", "--quiet", "--allow-empty", "-m", "c"],
            check=True,
        )
        return subprocess.run(
            ["git", "-C", str(root), "rev-parse", "HEAD"],
            capture_output=True,
            text=True,
            check=True,
        ).stdout.strip()

    write(root, f"{RULES}/old.rs", "<<<<<<< ours\n")
    monkeypatch.setenv("IGNITE_BASE", commit())
    # A tree with no change of its own, as tip verification's, is scanned whole.
    fails_at("conflict-markers", root, f"{RULES}/old.rs:1")
    # Each phase reads the same worktree through Git, even when it prepares more than one
    # check. Count subprocesses so the test is independent of the machine's load.
    git_calls: Mock = Mock(wraps=subprocess.run)
    monkeypatch.setattr(subprocess, "run", git_calls)

    def commands() -> list[str]:
        return [
            call.args[0][3]
            for call in git_calls.call_args_list
            if call.args[0][:3] == ["git", "-C", str(root)]
        ]

    monkeypatch.setattr(paths, "REPO", root)
    monkeypatch.delenv("IGNITE_RESULTS", raising=False)
    monkeypatch.setenv("IGNITE_GATE_PATHS", "[]")
    full_match: Callable[[PurePosixPath, str], bool] = PurePosixPath.full_match
    matched: list[tuple[PurePosixPath, str]] = []

    def count_match(path: PurePosixPath, pattern: str) -> bool:
        matched.append((path, pattern))
        return full_match(path, pattern)

    monkeypatch.setattr(PurePosixPath, "full_match", count_match)

    moved = "engine/cards/a/moved.rs"
    added = "engine/cards/a/added.rs"
    (root / moved).parent.mkdir(parents=True)
    (root / f"{RULES}/old.rs").rename(root / moved)
    write(root, added, ">>>>>>> theirs\n")
    inputs = {
        entry["check"]: entry["inputs"] for entry in rules.listing("source", root)
    }
    assert "source:discarded-push" in inputs, "the diff includes the deleted path"
    assert inputs["source:conflict-markers"] == [rules.SELF, added, moved]
    assert inputs["source:scenario-fixtures"][-2:] == [added, moved]
    # Both checks use this glob, and several whole-tree rules share input directories.
    assert matched.count((PurePosixPath(added), "**/*.rs")) == 1
    assert len(matched) == len(set(matched))
    assert commands().count("diff") == 1
    git_calls.reset_mock()
    assert rules.main(["run", "source", "conflict-markers", "scenario-fixtures"]) == 1
    assert commands().count("merge-base") == commands().count("diff") == 1
    assert (
        commands().count("ls-files") == 1
    ), "only untracked deltas, with no full inventory"
    marker_result = json.loads(capsys.readouterr().out.splitlines()[0])
    assert marker_result["outcome"] == "fail"
    assert marker_result["at"] == f"{added}:1"
    assert f"{moved}:1" in marker_result["message"]
    (root / added).unlink()
    fails_at("conflict-markers", root, f"{moved}:1")
    (root / moved).rename(root / f"{RULES}/old.rs")

    # The daemon requests a full listing on deletion and at the tip.
    monkeypatch.delenv("IGNITE_GATE_PATHS")
    # A run whose listing was narrowed still reads only what changed.
    monkeypatch.setenv("IGNITE_NARROWED", "1")
    (root / f"{RULES}/old.rs").unlink()
    git_calls.reset_mock()
    listing = {
        entry["check"]: entry["inputs"] for entry in rules.listing("source", root)
    }
    assert set(listing) == {check.full for check in rules.family_checks("source")}
    assert "**/*.rs" not in listing["source:conflict-markers"]
    assert commands() == ["ls-files"], "one inventory for all wildcard inputs"
    assert passes("conflict-markers", root)
    write(root, f"{RULES}/old.rs", "<<<<<<< ours\n")
    fails_at("conflict-markers", root, f"{RULES}/old.rs:1")

    write(root, "engine/cards/a/card.rs", "// a card\n")
    assert passes("conflict-markers", root)
    commit()
    assert passes("conflict-markers", root)
    write(root, "engine/cards/a/card.rs", ">>>>>>> theirs\n")
    fails_at("conflict-markers", root, "engine/cards/a/card.rs:1")
    # A change to the module that judges the files scans them all.
    write(root, "engine/cards/a/card.rs", "// a card\n")
    write(root, rules.SELF, "")
    fails_at("conflict-markers", root, f"{RULES}/old.rs:1")


def test_a_run_of_a_whole_listing_reads_the_whole_tree(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """`ignite test` on a tree that differs from staging by no file once passed without reading
    any, and the pass was stored for every tree with the same files."""
    root: Path = repository(tmp_path)

    def commit() -> str:
        subprocess.run(["git", "-C", str(root), "add", "-A"], check=True)
        subprocess.run(
            ["git", "-C", str(root), "-c", "user.name=t", "-c", "user.email=t@t"]
            + ["commit", "--quiet", "--allow-empty", "-m", "c"],
            check=True,
        )
        return subprocess.run(
            ["git", "-C", str(root), "rev-parse", "HEAD"],
            capture_output=True,
            text=True,
            check=True,
        ).stdout.strip()

    write(root, f"{RULES}/old.rs", "<<<<<<< ours\n")
    monkeypatch.setenv("IGNITE_BASE", commit())
    commit()
    monkeypatch.delenv("IGNITE_GATE_PATHS", raising=False)
    monkeypatch.delenv("IGNITE_NARROWED", raising=False)
    fails_at("conflict-markers", root, f"{RULES}/old.rs:1")
    monkeypatch.setenv("IGNITE_NARROWED", "1")
    assert passes("conflict-markers", root)


def test_citations_are_held_to_the_cached_release_in_code_and_in_docs(
    tmp_path: Path,
) -> None:
    root = repository(tmp_path)
    pin_rules(root)
    good = f'[CR 601.2a]({LINK}R6012a): "Propose the spell"\n'
    bad = f'[CR 601.2a]({LINK}R6012a): "not the rule\'s text"\n'
    write(root, "tools/src/a.py", "# " + good)
    write(root, "docs/a.md", good)
    assert passes("citations", root) and passes("citations-docs", root)
    write(root, "docs/b.md", bad)
    assert passes("citations", root)
    fails_at("citations-docs", root, "docs/b.md:1")
    write(root, "tools/src/b.py", "# " + bad)
    fails_at("citations", root, "tools/src/b.py:1")


def test_checks_that_need_the_rules_are_incomplete_when_they_cannot_be_fetched(
    tmp_path: Path,
) -> None:
    root = repository(tmp_path)
    pin_rules(root, cached=False)
    write(root, "data/oracle-divergences.json", "[]")
    write(root, "data/oracle-unconfirmed.json", "[]")
    write(root, "data/rule-ownership-allowlist.json", "[]")
    write(root, "tools/src/a.py", "# Nothing.\n")
    write(root, "docs/a.md", "Nothing.\n")
    for name in (
        "citations",
        "citations-docs",
        "rule-ownership",
        "divergences",
    ):
        result = outcome(name, root)
        assert result["outcome"] == "incomplete", (name, result)
        assert "could not be fetched" in str(result["message"])


def test_rulings_check_refills_a_missing_cache_and_blames_the_machine_if_it_cannot(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = repository(tmp_path)
    cached: Path = scryfall.cache_dir() / "rulings.jsonl.gz"
    cached.unlink(missing_ok=True)
    calls: list[str] = []

    def refuse(kind: str, refresh: bool = False) -> Path:
        calls.append(kind)
        raise OSError("offline")

    monkeypatch.setattr(scryfall, "bulk_file", refuse)
    result = outcome("rulings", root)
    assert result["outcome"] == "incomplete", result
    assert "machine fault" in str(result["message"]) and "offline" in str(
        result["message"]
    )

    def fill(kind: str, refresh: bool = False) -> Path:
        calls.append(kind)
        cached.write_bytes(gzip.compress(b""))
        return cached

    monkeypatch.setattr(scryfall, "bulk_file", fill)
    for filename in (
        "data/rulings-ledger.json",
        rulings.JUDGE_QUESTIONS,
        rulings.RULES_EXAMPLES,
    ):
        write(root, filename, "{}")
    write(root, "data/card-store.tsv", "")
    assert passes("rulings", root)
    assert calls == ["rulings", "rulings"]

    pin_rules(root)
    write(
        root,
        rulings.JUDGE_QUESTIONS,
        '{"https://magic.wizards.com/test": [{"hash": "012345abcdef", "cards": [], "unconfirmed": "Disputed."}]}',
    )
    assert passes("rulings", root)
    write(
        root,
        rulings.RULES_EXAMPLES,
        '{"601.2a": [{"hash": "012345abcdef", "cards": [], "unconfirmed": "Disputed."}]}',
    )
    result = outcome("rulings", root)
    assert result["outcome"] == "fail"
    assert "hash matches no example" in str(result["message"])


def test_divergences_and_rule_ownership_run_on_the_cached_release(
    tmp_path: Path,
) -> None:
    root = repository(tmp_path)
    pin_rules(root)
    write(root, "data/oracle-divergences.json", "[]")
    write(root, "data/oracle-unconfirmed.json", "[]")
    write(root, "data/rule-ownership-allowlist.json", "[]")
    write(root, f"{RULES}/casting/mod.rs", "//! Implements: CR 601.2\n")
    shared = f"{RULES}/casting/shared.rs"
    write(root, shared, "// CR 601.2\n")
    assert passes("divergences", root) and passes("rule-ownership", root)
    write(root, "data/oracle-divergences.json", "{}")
    assert outcome("divergences", root)["outcome"] == "fail"
    write(root, shared, "// CR 601.2\n// CR 601\n")
    result = outcome("rule-ownership", root)
    assert result["outcome"] == "fail" and result["at"] == f"{shared}:2"
    assert result["message"] == (
        f"{shared}:2: CR 601 is outside the module's Implements declaration; "
        "use 'see' for a cross-reference"
    )


HAVE_JUST: bool = shutil.which("just") is not None


@pytest.mark.skipif(not HAVE_JUST, reason="just is not installed")
def test_the_justfile_must_be_formatted_as_just_writes_it(tmp_path: Path) -> None:
    root = repository(tmp_path)
    write(root, "justfile", "default:\n    echo hi\n")
    if outcome("justfile-format", root)["outcome"] == "incomplete":
        pytest.skip("just is older than the justfile's format needs")
    assert passes("justfile-format", root)
    write(root, "justfile", "default :\n        echo   hi\n\n\n")
    assert outcome("justfile-format", root)["outcome"] == "fail"


def test_generated_pages_are_held_to_their_data(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = repository(tmp_path)
    assert passes("conventions", root)
    write(tmp_path, "page.md", "stale\n")
    monkeypatch.setattr(conventions, "PAGE", tmp_path / "page.md")
    result = outcome("conventions", root)
    assert result["outcome"] == "fail" and "is stale" in str(result["message"])


def test_run_writes_one_line_per_check_to_the_results_file(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = repository(tmp_path)
    write(root, "data/file-length-allowlist.json", "{}")
    monkeypatch.setattr(paths, "REPO", root)
    monkeypatch.setattr(
        file_length, "ALLOWLIST", root / "data/file-length-allowlist.json"
    )
    results = tmp_path / "results.jsonl"
    monkeypatch.setenv("IGNITE_RESULTS", str(results))
    assert rules.main(["run", "source", "source:file-length", "plan-references"]) == 0
    lines = [json.loads(line) for line in results.read_text().splitlines()]
    assert [(r["check"], r["outcome"]) for r in lines] == [
        ("source:file-length", "pass"),
        ("source:plan-references", "pass"),
    ]
    assert rules.main(["run", "source", "nope"]) == 2


def test_every_family_lists_its_checks_with_their_own_inputs(
    capsys: pytest.CaptureFixture[str],
) -> None:
    names = []
    for family in (
        "commit",
        "source",
        "markdown",
        "repository",
        "phase-drafts-borrowed",
        "phase-drafts-compile",
    ):
        assert rules.main(["list", family]) == 0
        for line in capsys.readouterr().out.splitlines():
            entry = json.loads(line)
            assert entry["check"].startswith(f"{family}:")
            assert all(isinstance(i, str) for i in entry["inputs"])
            names.append(entry["check"])
    assert len(names) == len(set(names)) == len(rules.CHECKS)
    # The always set of docs/ignite.md.
    wanted = {
        "commit-subject", "conflict-markers", "file-length", "markdown-conflict-markers",
        "justfile-format", "conventions", "banned", "card-names", "two-player",
        "board-door", "discarded-push", "plan-references", "citations", "rulings",
        "rule-ownership", "divergences",
    }  # fmt: skip
    assert wanted <= {c.name for c in rules.CHECKS}


def declared() -> dict[str, dict[str, object]]:
    text = (REPO / "ignite/checks/rules.toml").read_text()
    return tomllib.loads(text)["family"]


def matches(pattern: str, path: str) -> bool:
    """The glob of docs/ignite.md: `*` and `?` within a segment, `**` across segments."""
    out = ""
    i = 0
    while i < len(pattern):
        if pattern.startswith("**/", i):
            out, i = out + "(?:.*/)?", i + 3
        elif pattern.startswith("**", i):
            out, i = out + ".*", i + 2
        elif pattern[i] == "*":
            out, i = out + "[^/]*", i + 1
        elif pattern[i] == "?":
            out, i = out + "[^/]", i + 1
        else:
            out, i = out + re.escape(pattern[i]), i + 1
    return re.fullmatch(out, path) is not None


def reading(path: str) -> set[str]:
    """The checks whose input patterns, with their family's, match `path`."""
    families = declared()
    return {
        c.name
        for c in rules.CHECKS
        if any(
            matches(str(p), path)
            for p in [*families[c.family]["inputs"], *c.inputs]  # type: ignore[union-attr]
        )
    }


def test_the_manifest_declares_each_family_the_adapter_lists() -> None:
    families = declared()
    assert set(families) == {c.family for c in rules.CHECKS}
    for name, family in families.items():
        # The daily family drafts on a schedule, and no landing waits for it.
        daily = name == "phase-drafts-compile"
        assert family["kind"] == "regression"
        assert family.get("always", False) is not daily
        assert family.get("schedule_hours") == (24 if daily else None)
        assert family["adapter"] == "jsonl" and family["platforms"] == "any"
        assert f"rules list {name}" in str(family["list"])
        assert f"rules run {name} {{checks}}" in str(family["run"])


def test_a_documentation_change_reruns_only_the_markdown_checks() -> None:
    assert reading("docs/ignite.md") == {
        "markdown-conflict-markers",
        "citations-docs",
    }
    # And a change to rules code reads the rules checks, not the Markdown ones.
    code = reading("engine/crates/vellum_rules/src/combat/mod.rs")
    assert {
        "banned",
        "two-player",
        "board-door",
        "file-length",
        "rule-ownership",
    } <= code
    assert not code & {"markdown-conflict-markers", "citations-docs"}
    assert "rule-ownership" not in reading(
        "engine/cards/cards_1993/lea/grizzly_bears.rs"
    )
    # A change in vellum_cards triggers `banned`, while an unrelated crate does not.
    assert "banned" in reading("engine/crates/vellum_card_mutants/src/targets.rs")
    assert "banned" not in reading("engine/crates/vellum_kernel/src/state.rs")


FORBIDDEN = {
    "tokens", "lanes", "step_runner", "selection", "rust_fit", "python_fit", "runlog",
    "runstore", "verdicts", "budget", "hang", "flaky", "bisect", "slow_ci", "sweep",
    "nightly", "warm", "caches", "incidents", "deadline", "clock", "check_value", "checks",
}  # fmt: skip


def test_the_adapter_imports_no_orchestration() -> None:
    source = (REPO / "tools/src/vellum_tools/ignite/rules.py").read_text()
    imported: set[str] = set()
    for node in ast.walk(ast.parse(source)):
        if isinstance(node, ast.ImportFrom) and node.level == 2:
            imported.update(a.name for a in node.names)
            if node.module:
                imported.add(node.module.split(".")[0])
    assert imported and not imported & FORBIDDEN


def test_no_listed_input_matches_nothing() -> None:
    """Ignite refuses a check whose input pattern matches no tracked file: `source:citations`
    named `docs/*.json` and every landing failed with "invalid: docs/*.json: matches no tracked
    file". Each listed wildcard pattern must match something."""
    for family in sorted({c.family for c in rules.CHECKS}):
        for line in rules.listing(family, REPO):
            for pattern in line["inputs"]:
                if "*" in pattern and not pattern.endswith("/**"):
                    found = rules.git(
                        REPO,
                        "ls-files",
                        "-co",
                        "--exclude-standard",
                        "--",
                        f":(glob){pattern}",
                    )
                    assert found, f"{line['check']}: {pattern} matches no tracked file"


def test_literals_may_not_grow_past_the_allowlist(tmp_path: Path) -> None:
    root = repository(tmp_path)
    crate = "client/crates/game_hud/src"
    write(root, "data/literals-allowlist.json", '{"files": {}}')
    write(root, f"{crate}/a.rs", "fn f() { let _ = Msg::id(1); }\n")
    assert passes("literals", root)
    write(root, f"{crate}/b.rs", 'fn f() { let _ = Msg::Literal("x".into()); }\n')
    assert str(outcome("literals", root)["message"]).startswith(f"{crate}/b.rs")
    write(
        root, f"{crate}/b.rs", "#[cfg(test)]\nmod t { fn f() { Msg::Literal(1); } }\n"
    )
    assert passes("literals", root)
    write(root, f"{crate}/c.rs", 'fn f(b: B) { b.name(format!("a {}", 1)); }\n')
    assert outcome("literals", root)["outcome"] == "fail"
    write(
        root,
        "data/literals-allowlist.json",
        json.dumps({"files": {f"{crate}/c.rs": {"count": 1, "reason": "card name"}}}),
    )
    assert passes("literals", root)
    write(root, f"{crate}/c.rs", "fn f() {}\n")
    assert outcome("literals", root)["outcome"] == "fail"


def drafted_tree(root: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    """A tree whose one card file `just card ingest` wrote, with a drafter that now drafts
    the card differently. Returns the card file."""
    from vellum_tools import card_check, card_recall, card_store, draft, set_groups
    from vellum_tools.card_ingest import driver

    monkeypatch.setattr(
        card_check,
        "command",
        lambda args, cwd=paths.ENGINE: subprocess.CompletedProcess(args, 0, "", ""),
    )
    record: card_store.Json = {
        "name": "Grizzly Bears",
        "oracle_id": "x",
        "scryfall_id": "x",
        "first_set": "lea",
        "layout": "normal",
        "faces": [
            {
                "name": "Grizzly Bears",
                "mana_cost": "{1}{G}",
                "type_line": "Creature — Bear",
                "oracle_text": "When this creature enters, draw a card.",
                "power": "2",
                "toughness": "2",
            }
        ],
    }
    (root / "data").mkdir(exist_ok=True)
    card_store.write(
        root / "data" / "card-store.tsv",
        [card_store.line("card", "Grizzly Bears", record)],
    )
    path = set_groups.SetGroups().card_path(record, root / "engine" / "cards")
    path.parent.mkdir(parents=True)
    path.write_text(driver.text(record, draft.Draft("Printed::A.card()")))

    class Drafter:
        def draft(self, record: card_store.Json) -> draft.Draft:
            return draft.Draft("Printed::B.card()")

    monkeypatch.setattr(card_recall, "drafter", lambda sources, **_: Drafter())
    return path


def test_phase_drafts_asks_for_a_recall_then_for_a_hand_edit_to_be_read(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from vellum_tools import provisional
    from vellum_tools.card_ingest import marker

    root = repository(tmp_path)
    path = drafted_tree(root, monkeypatch)
    result = outcome("phase-drafts", root)
    assert result["outcome"] == "fail", result
    assert "run `just card recall`" in str(result["message"])
    # The location is the file's provisional line, which says that nobody has read it.
    line = marker.split(path.read_text())[0].count("\n") + 1
    assert str(result["at"]).endswith(
        f"engine/cards/cards_1993/lea/grizzly_bears.rs:{line}"
    )
    path.write_text(path.read_text() + "// read by hand\n")
    result = outcome("phase-drafts", root)
    assert result["outcome"] == "fail", result
    assert "this file was changed by hand: read it and run `just set read`" in str(
        result["message"]
    )
    path.write_text(provisional.stamp(path.read_text(), ["proof", "rulings", "ui"]))
    assert passes("phase-drafts", root)


def test_phase_drafts_has_no_verdict_without_the_phase_data(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from vellum_tools import card_recall

    root = repository(tmp_path)
    drafted_tree(root, monkeypatch)

    def unavailable(sources: object, **_: object) -> None:
        raise card_recall.Unavailable("Phase data unavailable: offline")

    monkeypatch.setattr(card_recall, "drafter", unavailable)
    result = outcome("phase-drafts", root)
    assert result["outcome"] == "incomplete", result
    assert "offline" in str(result["message"])


def test_banned_engine_types_are_rejected_except_in_allowed_files(
    tmp_path: Path,
) -> None:
    root = repository(tmp_path)
    write(
        root,
        "data/engine-banned.json",
        (REPO / "data/engine-banned.json").read_text(encoding="utf-8"),
    )

    # A new clean file passes; a new file with a banned type fails.
    write(root, f"{RULES}/new_clean.rs", "pub fn ok() {}\n")
    assert passes("banned", root)
    write(
        root,
        "engine/crates/vellum_cards/src/new_bad.rs",
        "use std::collections::HashMap;\n",
    )
    fails_at("banned", root, "engine/crates/vellum_cards/src/new_bad.rs:1")
    (root / "engine/crates/vellum_cards/src/new_bad.rs").unlink()

    # A changed file introducing a banned clock fails, then passes once fixed.
    write(root, f"{RULES}/new_clean.rs", "pub fn now() { let _ = Instant::now(); }\n")
    fails_at("banned", root, f"{RULES}/new_clean.rs:1")
    write(root, f"{RULES}/new_clean.rs", "pub fn ok() {}\n")
    assert passes("banned", root)

    # An allowed use in its scoped exception file passes.
    targets = "engine/crates/vellum_card_mutants/src/targets.rs"
    write(root, targets, "thread_local! { static TARGETS: () = (); }\n")
    assert passes("banned", root)

    # The same use outside its allowed file fails (including path-suffix lookalikes).
    other = "engine/crates/vellum_card_mutants/src/other_targets.rs"
    write(root, other, "thread_local! { static OTHER: () = (); }\n")
    fails_at("banned", root, f"{other}:1")
    (root / other).unlink()

    lookalike = f"{RULES}/not_coverage.rs"
    write(root, lookalike, "thread_local! { static X: () = (); }\n")
    fails_at("banned", root, f"{lookalike}:1")
    (root / lookalike).unlink()

    # A different banned name in the scoped exception file still fails.
    write(root, targets, "use std::collections::HashSet;\n")
    fails_at("banned", root, f"{targets}:1")


def test_phase_drafts_batches_rustfmt_and_falls_back_on_error(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from collections.abc import Callable

    from vellum_tools import card_check, card_recall, card_store, draft, set_groups
    from vellum_tools.card_ingest import driver

    root = repository(tmp_path)
    names = ["Grizzly Bears", "Runeclaw Bear", "Ashcoat Bear", "Broken Bear"]

    def make_record(name: str) -> card_store.Json:
        return {
            "name": name,
            "oracle_id": name,
            "scryfall_id": name,
            "first_set": "lea",
            "layout": "normal",
            "faces": [
                {
                    "name": name,
                    "mana_cost": "{1}{G}",
                    "type_line": "Creature — Bear",
                    "oracle_text": "When this creature enters, draw a card.",
                    "power": "2",
                    "toughness": "2",
                }
            ],
        }

    records: list[card_store.Json] = [make_record(name) for name in names]
    (root / "data").mkdir(exist_ok=True)
    card_store.write(
        root / "data" / "card-store.tsv",
        [card_store.line("card", str(record["name"]), record) for record in records],
    )
    proposals = {
        "Grizzly Bears": draft.Draft("Printed::A.card().with(when_enters(draw(1)))"),
        "Runeclaw Bear": draft.Draft("Printed::B.card().with(when_enters(draw(2)))"),
        "Ashcoat Bear": draft.Draft("Printed::C.card().with(when_enters(draw(3)))"),
        "Broken Bear": draft.Draft("Printed::D.card().with(unclosed("),
    }
    groups = set_groups.SetGroups()
    # Write each card using single-card `driver.text` so `phase-drafts` proves batched
    # formatting and marker stamping match single-card output byte for byte.
    for record in records[:3]:
        path = groups.card_path(record, root / "engine" / "cards")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(driver.text(record, proposals[str(record["name"])]))

    class Drafter:
        def draft(self, record: card_store.Json) -> draft.Draft:
            return proposals[str(record["name"])]

    monkeypatch.setattr(card_recall, "drafter", lambda sources, **_: Drafter())

    real_command: Callable[..., object] = card_check.command
    rustfmt_calls: list[list[str]] = []

    def spy_command(
        args: list[str], cwd: Path = paths.ENGINE, env: dict[str, str] | None = None
    ) -> object:
        if args and args[0] == "rustfmt":
            rustfmt_calls.append(args)
        return real_command(args, cwd=cwd, env=env)

    monkeypatch.setattr(card_check, "command", spy_command)
    assert passes("phase-drafts", root)
    assert len(rustfmt_calls) == 1

    # Adding a card whose draft fails rustfmt still matches single-card output via fallback.
    broken_record = records[3]
    broken_path = groups.card_path(broken_record, root / "engine" / "cards")
    broken_path.write_text(driver.text(broken_record, proposals["Broken Bear"]))
    rustfmt_calls.clear()
    assert passes("phase-drafts", root)
    # 1 failing batch call + 4 single-file fallback calls.
    assert len(rustfmt_calls) == 5


def test_a_card_file_with_the_former_draft_line_is_refused(tmp_path: Path) -> None:
    card = "engine/cards/cards_1993/lea/old_bear.rs"
    write(tmp_path, card, "// Phase draft 0123456789ab: x\nstatic CARD: u8 = 0;\n")

    found = rules.phase_drafts_check(tmp_path)

    assert len(found) == 1
    assert found[0].startswith(f"{card}: ")
