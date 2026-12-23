from __future__ import annotations

import json
from collections.abc import Sequence
from pathlib import Path

import pytest

from vellum_tools.ignite import client
from vellum_tools.ignite import recording_references as refs
from .test_client_pack import encode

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


def test_only_a_stale_generated_name_passes_both_validators(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from vellum_tools.ignite import client_validation

    root: Path = tree(tmp_path)
    data: Path = root / "data/client"
    (data / "fixtures.json").write_text('{"fixtures":[{"name":"opening-hand"}]}')
    monkeypatch.setattr(refs.paths, "DATA", data)
    current: str = "alpha/generated-2-new-words"
    recorded: Path = root / "recordings.bin"
    recorded.write_bytes(encode([(current, 0, "[]"), ("opening-hand", 0, "[]")]))
    monkeypatch.setattr(client_validation, "recordings", lambda _: recorded)
    monkeypatch.setattr(refs, "generated_names", lambda *_: {current, "opening-hand"})

    def outcomes(line: str) -> tuple[str, str]:
        (data / "corpus.txt").write_text(f"opening-hand\n{line}\n")
        validation = client_validation.run(tmp_path, ["client-validation:corpus"])
        checked = refs.run(root, [refs.group(line)])
        return validation[0].outcome, checked[0].outcome

    assert outcomes("alpha/generated-1-old-words") == ("pass", "pass")
    # A card with no generated recording left has stale lines that stand for nothing.
    assert outcomes("beta/generated-1-old-words") == ("pass", "pass")
    for unknown in (
        "alpha/hand-written",
        "alpha/generated-by-hand",
        "old-fixture",
        "story/old",
        "nobody/generated-1-old-words",
    ):
        assert outcomes(unknown) == ("fail", "fail"), unknown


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
