from __future__ import annotations

import json
import subprocess
from collections.abc import Sequence
from pathlib import Path

import pytest

from vellum_tools.ignite import client
from vellum_tools.ignite import recording_references as refs

CORPUS = "alpha/cast\nalpha/gone\nbeta/cast\nopening-hand\n"


def tree(tmp_path: Path) -> Path:
    (tmp_path / "data/client").mkdir(parents=True)
    (tmp_path / "data/client/corpus.txt").write_text(CORPUS)
    for crate, name in (("one/set", "Alpha"), ("one/set", "Beta")):
        directory = tmp_path / "engine/cards" / crate
        directory.mkdir(parents=True, exist_ok=True)
        (directory / f"{name.lower()}.rs").write_text(f"//! {name} {{1}}\n")
    return tmp_path


def test_each_card_and_the_fixture_lines_get_a_check_with_their_files(
    tmp_path: Path,
) -> None:
    listed = {entry.check: entry.inputs for entry in refs.listing(tree(tmp_path))}
    assert listed == {
        "recording-references:alpha": ["engine/cards/one/set/alpha.rs"],
        "recording-references:beta": ["engine/cards/one/set/beta.rs"],
        "recording-references:fixture-lines": [],
    }


def test_a_line_naming_no_generated_recording_fails_only_its_check(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = tree(tmp_path)
    asked: list[Sequence[str]] = []

    def names(_: Path, lines: Sequence[str]) -> set[str]:
        asked.append(lines)
        return {"alpha/cast", "beta/cast", "opening-hand"}

    monkeypatch.setattr(refs, "generated_names", names)
    results = {r.check: r for r in refs.run(root, ["recording-references:alpha"])}
    assert asked == [["alpha/cast", "alpha/gone"]]
    failed = results["recording-references:alpha"]
    assert failed.outcome == "fail"
    assert failed.message == "data/client/corpus.txt:2: no recording named 'alpha/gone'"
    both = {
        r.check: r.outcome
        for r in refs.run(
            root, ["recording-references:beta", "recording-references:fixture-lines"]
        )
    }
    assert both == {
        "recording-references:beta": "pass",
        "recording-references:fixture-lines": "pass",
    }


def test_a_failed_name_generation_fails_every_named_check(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    def broken(_: Path, __: Sequence[str]) -> set[str]:
        raise ValueError("corpus-names: exit 1")

    monkeypatch.setattr(refs, "generated_names", broken)
    results = refs.run(tree(tmp_path), ["recording-references:beta"])
    assert [(r.outcome, r.message) for r in results] == [
        ("fail", "corpus-names: exit 1")
    ]


def test_broken_card_and_fixture_references_fail_before_recording(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from vellum_tools.ignite import client_validation

    root = tree(tmp_path)
    data = root / "data/client"
    (data / "fixtures.json").write_text('{"fixtures":[{"name":"opening-hand"}]}')
    monkeypatch.setattr(refs.paths, "DATA", data)
    assert refs.static_problems(root) == []
    (data / "corpus.txt").write_text("unknown/cast\nalpha/\nunknown-fixture\n")
    expected = [
        refs.pack.corpus_error(n, name)
        for n, name in enumerate(["unknown/cast", "alpha/", "unknown-fixture"], 1)
    ]
    assert client.SOURCE_RULES["corpus-references"](root) == expected
    results = client_validation.run(tmp_path, ["client-validation:corpus"])
    assert len(results) == 1 and results[0].outcome == "fail"
    assert results[0].message == "\n".join(expected)


def test_a_library_file_that_names_a_card_is_its_input(tmp_path: Path) -> None:
    root = tree(tmp_path)
    library = root / refs.LIBRARY
    library.mkdir(parents=True)
    (library / "paid.rs").write_text(
        "// Beta is named only in this comment.\nconst ALPHA: &str = names::ALPHA;\n"
    )
    listed = {entry.check: entry.inputs for entry in refs.listing(root)}
    assert listed["recording-references:alpha"] == [
        "engine/cards/one/set/alpha.rs",
        f"{refs.LIBRARY}/paid.rs",
    ]
    assert listed["recording-references:beta"] == ["engine/cards/one/set/beta.rs"]


def test_a_gate_lists_only_the_checks_its_paths_can_rename(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    root = tree(tmp_path)
    monkeypatch.chdir(root)

    def gate(paths: list[str]) -> list[str]:
        monkeypatch.setenv("IGNITE_GATE_PATHS", json.dumps(paths))
        assert refs.main(["list"]) == 0
        return [
            json.loads(line)["check"] for line in capsys.readouterr().out.splitlines()
        ]

    assert gate(["engine/cards/one/set/beta.rs"]) == ["recording-references:beta"]
    assert gate([f"{refs.LIBRARY}/paid.rs"]) == []
    assert gate([f"{refs.NAMERS}auto/definition.rs"]) == [
        "recording-references:alpha",
        "recording-references:beta",
        "recording-references:fixture-lines",
    ]
    assert gate([f"{refs.GENERATOR}witness/regeneration.rs"]) == [
        "recording-references:alpha",
        "recording-references:beta",
        "recording-references:fixture-lines",
    ]


def test_source_gate_checks_only_names_the_edit_can_change(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    root: Path = tree(tmp_path)
    library = root / refs.LIBRARY / "paid.rs"
    library.parent.mkdir(parents=True)
    library.write_text("const ALPHA: &str = names::ALPHA;")
    namer = root / refs.NAMERS / "mod.rs"
    namer.parent.mkdir(parents=True)
    namer.touch()
    history: Path = root / "history.json"
    monkeypatch.setenv("IGNITE_STAGE_HISTORY", str(history))
    monkeypatch.delenv("IGNITE_RESULTS", raising=False)
    monkeypatch.setattr(client.paths, "REPO", root)
    check: str = "client-source:corpus-names"

    def listing(path: str, stage: str = "gate") -> dict[str, str]:
        history.write_text(json.dumps({"changed_paths": [path]}))
        assert client.main(["client-source", "list", "--stage", stage]) == 0
        entries = [json.loads(line) for line in capsys.readouterr().out.splitlines()]
        assert any(e["check"] == "client-source:corpus-references" for e in entries)
        return {e["check"]: e["digest"] for e in entries if e["check"] == check}

    calls: list[list[str]] = []

    def generate(args: list[str], **kwargs: object) -> subprocess.CompletedProcess[str]:
        assert kwargs["cwd"] == root / "engine"
        if args[0] == "cargo":
            assert args[-2:] == ["--bin", "vellum_cli"]
            return subprocess.CompletedProcess[str](args, 0, "", "")
        assert args[1] == "corpus-names"
        calls.append(Path(args[2]).read_text().splitlines())
        return subprocess.CompletedProcess[str](
            args, 0, "alpha/cast\nbeta/cast\nopening-hand\n", ""
        )

    monkeypatch.setattr(subprocess, "run", generate)
    alpha = "engine/cards/one/set/alpha.rs"
    beta = "engine/cards/one/set/beta.rs"
    assert not listing("engine/crates/vellum_rules/src/lib.rs")
    for stage in ("author", "candidate", "legacy"):
        assert not listing(alpha, stage)
    beta_digest = listing(beta)[check]
    for path in (alpha, library.relative_to(root).as_posix()):
        assert listing(path)[check] != beta_digest
        assert client.main(["client-source", "run", check]) == 1
        assert json.loads(capsys.readouterr().out)["message"] == (
            "data/client/corpus.txt:2: no recording named 'alpha/gone'"
        )
        assert calls.pop() == ["alpha/cast", "alpha/gone"]
    assert listing(beta)
    assert client.source_run([check])[0].outcome == "pass"
    assert calls.pop() == ["beta/cast"]
    assert listing(namer.relative_to(root).as_posix())
    assert client.source_run([check])[0].outcome == "fail"
    assert calls.pop() == CORPUS.splitlines()
    library.unlink()
    assert listing(library.relative_to(root).as_posix())
    assert client.source_run([check])[0].outcome == "fail"
    assert calls.pop() == CORPUS.splitlines()


def test_generated_names_depend_on_candidates_outside_the_card_files(
    tmp_path: Path,
) -> None:
    root = tree(tmp_path)
    (root / "data/client/corpus.txt").write_text(
        CORPUS + "alpha/generated-1-play-from-hand\nalpha/generated-2-play-from-hand\n"
    )
    checks = refs.listing(root)
    alpha, beta, _ = checks
    assert alpha.inputs == ["engine/cards/*/*/*.rs", "engine/cards/one/set/alpha.rs"]
    assert refs.affected(checks, ["engine/cards/two/set/new.rs"]) == [alpha]
    assert refs.affected(checks, ["engine/cards/one/set/beta.rs"]) == [alpha, beta]
    assert refs.affected(checks, ["engine/cards/one/lib.rs"]) == []
    assert refs.affected(checks, [f"{refs.LIBRARY}/paid.rs"]) == []
