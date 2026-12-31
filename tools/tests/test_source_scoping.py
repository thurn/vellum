"""Regression tests ensuring dominant `source` checks stay scoped to the landing diff."""

from __future__ import annotations

import json
import subprocess
from pathlib import Path
from unittest.mock import Mock

import pytest

from vellum_tools import (
    board_door,
    card_names,
    check_inputs,
    file_length,
    literals,
    rulings,
    scenario_guards,
    test_modules,
    two_player,
)
from vellum_tools.ignite import rules
from vellum_tools.ignite.rule_files import RuleFiles


def _write(root: Path, rel: str, text: str) -> None:
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="\n")


def _commit(root: Path, message: str = "chore: fixture") -> str:
    subprocess.run(["git", "-C", str(root), "add", "-A"], check=True)
    subprocess.run(
        [
            "git",
            "-C",
            str(root),
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "--quiet",
            "--allow-empty",
            "-m",
            message,
        ],
        check=True,
    )
    return subprocess.run(
        ["git", "-C", str(root), "rev-parse", "HEAD"],
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()


def _init_repo(tmp_path: Path) -> Path:
    root = tmp_path / "repo"
    root.mkdir()
    subprocess.run(["git", "init", "--quiet", str(root)], check=True)
    return root


def test_dominant_source_checks_are_file_local() -> None:
    scoped = {
        "file-length",
        "literals",
        "check-inputs",
        "card-names",
        "scenario-guards",
        "test-modules",
        "two-player",
        "board-door",
    }
    by_name = {check.name: check for check in rules.family_checks("source")}
    for name in scoped:
        assert by_name[name].file_local, f"source:{name} must stay file_local"


def test_per_file_checks_skip_untouched_files_on_landing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = _init_repo(tmp_path)
    untouched_rules = "engine/crates/vellum_rules/src/old.rs"
    untouched_card = "engine/cards/cards_2020/znr/old_card.rs"
    untouched_hud = "client/crates/game_hud/src/old.rs"
    touched_rules = "engine/crates/vellum_rules/src/new.rs"
    touched_card = "engine/cards/cards_2020/znr/new_card.rs"
    touched_hud = "client/crates/game_hud/src/new.rs"

    _write(
        root,
        untouched_rules,
        "fn old() { let _ = TwoPlayerSeat::A; state.board(); }\n" + "// line\n" * 870,
    )
    _write(root, untouched_card, "pub mod scenarios {}\n")
    _write(root, untouched_hud, 'fn old() { label("Hardcoded"); }\n')
    _write(root, "data/file-length-allowlist.json", "{}\n")
    _write(root, "data/literals-allowlist.json", '{"files": {}}\n')
    _write(root, "data/card-names-allowlist.json", '{"names": {}, "mechanics": []}\n')

    base = _commit(root, "chore: base")
    monkeypatch.setenv("IGNITE_BASE", base)
    monkeypatch.setenv("IGNITE_GATE_PATHS", "[]")
    monkeypatch.setattr(
        card_names, "current_index", lambda: card_names.NameIndex(["Lightning Bolt"])
    )

    # Full scan (no diff) catches the untouched violations.
    assert file_length.check(root, root / "data/file-length-allowlist.json")
    assert literals.check(root, root / "data/literals-allowlist.json")
    assert two_player.check(root)
    assert board_door.check(root)
    assert scenario_guards.check(root)

    # Touching clean files passes every scoped check without scanning untouched ones.
    _write(root, touched_rules, "fn clean() {}\n")
    _write(root, touched_card, '#[cfg(feature = "scenarios")]\npub mod scenarios {}\n')
    _write(root, touched_hud, "fn clean() {}\n")

    files = RuleFiles(root)
    for name in (
        "file-length",
        "literals",
        "two-player",
        "board-door",
        "scenario-guards",
        "card-names",
    ):
        (check,) = rules.find("source", [name])
        assert rules.result(check, files)["outcome"] == "pass", name

    # Violating a touched file still fails the corresponding scoped check.
    _write(root, touched_rules, "fn bad() { let _ = TwoPlayerSeat::A; }\n")
    _write(root, touched_card, "pub mod scenarios {}\n")
    _write(root, touched_hud, 'fn bad() { label("Bad"); }\n')

    files = RuleFiles(root)
    for name in ("two-player", "scenario-guards", "literals"):
        (check,) = rules.find("source", [name])
        res = rules.result(check, files)
        assert res["outcome"] == "fail", name
        assert "old" not in str(res["message"])


def test_allowlist_checks_report_deleted_entries_when_scoped(tmp_path: Path) -> None:
    root = _init_repo(tmp_path)
    long_file = "engine/crates/vellum_rules/src/long.rs"
    lit_file = "client/crates/game_hud/src/lit.rs"
    name_file = "engine/crates/vellum_rules/src/named.rs"

    _write(root, long_file, "// line\n" * 870)
    _write(root, lit_file, 'fn a() { label("Hello"); }\n')
    _write(root, name_file, 'fn a() { let _ = "Lightning Bolt"; }\n')
    _write(root, "data/file-length-allowlist.json", json.dumps({long_file: 870}))
    _write(
        root,
        "data/literals-allowlist.json",
        json.dumps({"files": {lit_file: {"count": 1, "reason": "fixture"}}}),
    )
    _write(
        root,
        "data/card-names-allowlist.json",
        json.dumps({"names": {name_file: 1}, "mechanics": []}),
    )

    index = card_names.NameIndex(["Lightning Bolt"])
    assert not file_length.check(
        root, root / "data/file-length-allowlist.json", only=[long_file]
    )
    assert not literals.check(
        root, root / "data/literals-allowlist.json", only=[lit_file]
    )
    assert not card_names.check(
        root, root / "data/card-names-allowlist.json", index, only=[name_file]
    )

    # Deleting each allowlisted file fails its scoped check.
    (root / long_file).unlink()
    (root / lit_file).unlink()
    (root / name_file).unlink()

    assert file_length.check(
        root, root / "data/file-length-allowlist.json", only=[long_file]
    )
    assert literals.check(root, root / "data/literals-allowlist.json", only=[lit_file])
    assert card_names.check(
        root, root / "data/card-names-allowlist.json", index, only=[name_file]
    )


def test_check_inputs_scopes_rust_only_and_falls_back_for_data(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = _init_repo(tmp_path)
    untouched = "engine/crates/foo/src/tests.rs"
    touched = "engine/crates/foo/src/lib.rs"
    _write(root, untouched, 'fn t() { let _ = std::fs::read("data/a.txt"); }\n')
    _write(root, touched, "pub fn ok() {}\n")
    _write(root, "data/a.txt", "a\n")
    base = _commit(root, "chore: base")
    monkeypatch.setenv("IGNITE_BASE", base)
    monkeypatch.setenv("IGNITE_NARROWED", "1")

    # Editing only a Rust file skips untouched test files.
    _write(root, touched, "pub fn ok() { let _ = 1; }\n")
    (check,) = rules.find("source", ["check-inputs"])
    assert rules.result(check, RuleFiles(root))["outcome"] == "pass"

    # Adding a non-Rust file falls back to scanning all tracked Rust files.
    _write(root, "data/b.txt", "b\n")
    res = rules.result(check, RuleFiles(root))
    assert res["outcome"] == "fail"
    assert untouched in str(res["message"])

    # Direct scoped API skips untouched files.
    assert not check_inputs.check(
        root, [untouched, touched, "data/a.txt"], only=[touched]
    )


def test_test_modules_scopes_to_affected_crates(tmp_path: Path) -> None:
    root = _init_repo(tmp_path)
    _write(root, "engine/crates/bad/Cargo.toml", '[package]\nname = "bad"\n')
    _write(root, "engine/crates/bad/src/lib.rs", "mod tests;\n")
    _write(root, "engine/crates/bad/src/tests.rs", "pub fn t() {}\n")
    _write(root, "engine/crates/good/Cargo.toml", '[package]\nname = "good"\n')
    _write(root, "engine/crates/good/src/lib.rs", "pub fn ok() {}\n")

    assert not test_modules.check(root, only=["engine/crates/good/src/lib.rs"])
    assert test_modules.check(root, only=["engine/crates/bad/src/lib.rs"])


def test_rulings_audit_tree_scans_library_scenarios_once(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = _init_repo(tmp_path)
    _write(root, "data/rulings-ledger.json", "{}\n")
    _write(root, "data/judge-questions.json", "{}\n")
    _write(root, "data/rules-examples.json", "{}\n")
    _write(root, "data/card-store.tsv", "")
    _write(root, f"{rulings.LIBRARY_DIR}/sample.rs", "")

    spy = Mock(wraps=rulings.scenarios)
    monkeypatch.setattr(rulings, "scenarios", spy)
    monkeypatch.setattr(rulings.vocabulary, "entries", list)
    rulings.audit_tree(root, root / "missing.jsonl.gz")
    assert spy.call_count == 1


def test_a_landing_is_refused_for_a_finding_the_tip_does_not_have(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root: Path = _init_repo(tmp_path)
    # The other file-local checks need allowlists and data this tree does not have.
    monkeypatch.setattr(
        rules, "FILE_LOCAL", tuple(rules.find("source", ["conflict-markers"]))
    )
    red = "engine/crates/vellum_rules/src/red.rs"
    added = "engine/crates/vellum_rules/src/added.rs"
    _write(root, red, "<<<<<<< ours\n")
    monkeypatch.setenv("IGNITE_BASE", _commit(root, "chore: base"))
    monkeypatch.setenv("IGNITE_NARROWED", "1")

    def result(name: str) -> dict[str, object]:
        (check,) = rules.find("source", [name])
        return rules.result(check, root)

    # At the tip the file-local check is red, and there is nothing new.
    assert result("conflict-markers")["outcome"] == "fail"
    assert result("new-findings") == {
        "check": "source:new-findings",
        "outcome": "pass",
    }

    # A change that only moves the old finding down adds nothing.
    _write(root, red, "// moved\n<<<<<<< ours\n")
    assert result("conflict-markers")["outcome"] == "fail"
    assert result("new-findings")["outcome"] == "pass"

    # A second finding in the same file, and one in a new file, are the change's.
    _write(root, red, "<<<<<<< ours\n<<<<<<< ours\n")
    _write(root, added, ">>>>>>> theirs\n")
    refused = result("new-findings")
    assert refused["outcome"] == "fail"
    message = str(refused["message"])
    assert f"{added}:1: conflict marker [source:conflict-markers]" in message
    assert message.count(red) == 1
