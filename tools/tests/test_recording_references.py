from __future__ import annotations

import json
import os
from collections.abc import Callable, Sequence
from pathlib import Path

import pytest

from vellum_tools.ignite import client
from vellum_tools.ignite import recording_references as refs
from vellum_tools.ignite import script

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
    assert failed.message == (
        "data/client/corpus.txt:2: no recording named 'alpha/gone'; "
        "run `just client corpus --update alpha/`, which records only that card"
    )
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
    monkeypatch.setattr(client_validation, "unmade_fixtures", lambda *_: [])
    assert refs.static_problems(root) == []
    (data / "corpus.txt").write_text("unknown/cast\nalpha/\nunknown-fixture\n")
    expected = [
        refs.pack.corpus_error(n, name)
        for n, name in enumerate(["unknown/cast", "alpha/", "unknown-fixture"], 1)
    ]
    assert client.SOURCE_RULES["corpus-references"](root) == expected
    # None appears in the verified manifest, so the corpus check fails them too.
    monkeypatch.setattr(
        client_validation,
        "recording_manifest",
        lambda _, **_options: {("opening-hand", 0)},
    )
    results = client_validation.run(tmp_path, ["client-validation:corpus"])
    assert len(results) == 1 and results[0].outcome == "fail"
    assert [line.split(";")[0] for line in results[0].message.splitlines()] == expected


def test_only_a_stale_generated_name_passes_both_validators(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from vellum_tools.ignite import client_validation

    root: Path = tree(tmp_path)
    data: Path = root / "data/client"
    (data / "fixtures.json").write_text('{"fixtures":[{"name":"opening-hand"}]}')
    monkeypatch.setattr(refs.paths, "DATA", data)
    monkeypatch.setattr(client_validation, "unmade_fixtures", lambda *_: [])
    current: str = "alpha/generated-2-new-words"
    monkeypatch.setattr(
        client_validation,
        "recording_manifest",
        lambda _, **_options: {(current, 0), ("opening-hand", 0)},
    )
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
    ):
        assert outcomes(unknown) == ("fail", "fail"), unknown
    # A generated name of a card that does not exist is left to the source rule.
    unknown = "nobody/generated-1-old-words"
    assert outcomes(unknown) == ("pass", "fail")
    assert client.SOURCE_RULES["corpus-references"](root) == [
        refs.pack.corpus_error(2, unknown)
    ]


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
    library = root / refs.LIBRARY
    library.mkdir(parents=True)
    (library / "paid.rs").write_text("pub fn costs() {}")
    assert gate([f"{refs.LIBRARY}/paid.rs"]) == []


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
    # A gate leaves such an edit to the candidate, which lists every check.
    assert refs.affected(checks, ["engine/cards/two/set/new.rs"]) == []
    assert refs.affected(checks, ["engine/cards/one/set/beta.rs"]) == [beta]
    assert refs.affected(checks, ["engine/cards/one/lib.rs"]) == []
    assert refs.affected(checks, [f"{refs.LIBRARY}/paid.rs"]) == []


def test_a_command_reads_and_parses_each_file_it_needs_once(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root: Path = tree(tmp_path)
    cards = root / "engine/cards/one/set"
    (cards / "alpha.rs").write_text("//! Alpha {1}\nconst A: &str = names::LAND;\n")
    (cards / "beta.rs").write_text("//! Beta {1}\nconst B: &str = names::LAND;\n")
    (cards / "land.rs").write_text("//! Land {1}\n")
    (cards / "other.rs").write_text("//! Other {1}\n")
    library = root / refs.LIBRARY
    library.mkdir(parents=True)
    (library / "paid.rs").write_text("const BETA: &str = names::BETA;\n")
    data = root / "data/client"
    (data / "fixtures.json").write_text('{"fixtures":[{"name":"opening-hand"}]}')
    monkeypatch.setattr(refs.paths, "DATA", data)

    reads: list[str] = []
    parses: list[str] = []
    read_text: Callable[..., str] = Path.read_text
    references: Callable[[str], set[str]] = script.references

    def read(path: Path, encoding: str | None = None) -> str:
        if path.suffix == ".rs":
            reads.append(path.stem)
        return read_text(path, encoding=encoding)

    def parse(text: str) -> set[str]:
        parses.append(text)
        return references(text)

    monkeypatch.setattr(Path, "read_text", read)
    monkeypatch.setattr(refs, "references", parse)

    def work(edited: list[str]) -> tuple[list[str], list[str], int]:
        reads.clear()
        parses.clear()
        checks = [entry.check for entry in refs.listing(root, edited)]
        return checks, sorted(reads), len(parses)

    every_file = ["alpha", "beta", "land", "other", "paid"]
    # The library file, the two corpus cards and the land they share are each parsed once.
    assert work(["engine/cards/one/set/other.rs"]) == ([], every_file, 4)
    # A second pass reads the edited source and keeps both sides of its dependency lookup.
    land = cards / "land.rs"
    stamp = land.stat()
    land.write_text("//! Land {2}\n")
    os.utime(land, ns=(stamp.st_atime_ns, stamp.st_mtime_ns))
    assert work(["engine/cards/one/set/land.rs"]) == (
        ["recording-references:alpha", "recording-references:beta"],
        every_file if os.name == "nt" else ["land"],
        4 if os.name == "nt" else 1,
    )
    # A library edit needs only the dependencies of the cards it names.
    assert work([f"{refs.LIBRARY}/paid.rs"]) == (
        ["recording-references:beta"],
        every_file if os.name == "nt" else [],
        3 if os.name == "nt" else 0,
    )
    assert work(["tools/README.md"]) == ([], [], 0)

    def cards_read() -> list[str]:
        return sorted(set(reads) - {"paid"})

    reads.clear()
    (data / "corpus.txt").write_text("alpha/cast\nunknown-fixture\n")
    assert refs.static_problems(root) == [refs.pack.corpus_error(2, "unknown-fixture")]
    assert cards_read() == (["alpha"] if os.name == "nt" else [])
    # An accented name is missing from the module's spelling, and is still found by it.
    (cards / "dandan.rs").write_text("//! Dandân {U}{U}\n")
    (data / "corpus.txt").write_text("dandn/cast\n")
    reads.clear()
    assert refs.static_problems(root) == []
    assert cards_read() == ["dandan"]
    reads.clear()
    monkeypatch.setattr(refs, "generated_names", lambda *_: {"alpha/cast"})
    (data / "corpus.txt").write_text("alpha/cast\n")
    assert refs.run(root, ["recording-references:alpha"])[0].outcome == "pass"
    assert cards_read() == []


def test_a_narrow_listing_still_checks_deleted_cards_and_renamed_moments(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root: Path = tree(tmp_path)
    cards = root / "engine/cards/one/set"
    alpha, beta = cards / "alpha.rs", cards / "beta.rs"
    corpus = root / "data/client/corpus.txt"
    corpus.write_text("alpha/cast\nbeta/cast\n")
    monkeypatch.setattr(
        refs,
        "generated_names",
        lambda *_: {
            f"{file.stem}/{moment}"
            for file in cards.glob("*.rs")
            for moment in file.read_text().splitlines()[1:]
        },
    )
    alpha.write_text("//! Alpha {1}\ncast\n")
    beta.write_text("//! Beta {1}\ncast\n")

    def outcomes(paths: list[Path] | None = None) -> dict[str, str]:
        checks = refs.listing(
            root,
            (
                None
                if paths is None
                else [path.relative_to(root).as_posix() for path in paths]
            ),
        )
        return {
            result.check: result.outcome
            for result in refs.run(root, [c.check for c in checks])
        }

    assert outcomes() == {refs.PREFIX + "alpha": "pass", refs.PREFIX + "beta": "pass"}
    alpha.write_text("//! Alpha {1}\nrenamed\n")
    assert outcomes([alpha]) == {refs.PREFIX + "alpha": "fail"}
    beta.unlink()
    corpus.write_text("alpha/renamed\nbeta/cast\n")
    assert outcomes([beta]) == {
        refs.PREFIX + "alpha": "pass",
        refs.PREFIX + "beta": "fail",
    }
    corpus.write_text("alpha/nonexistent\n")
    assert outcomes() == {refs.PREFIX + "alpha": "fail"}
