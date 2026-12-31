"""A corpus sweep reports the recordings it cannot cover and resumes completed parts."""

import argparse
import json
import os
import subprocess
import sys
from collections.abc import Iterator
from contextlib import contextmanager, nullcontext
from pathlib import Path
from unittest.mock import patch

import pytest

from vellum_tools import progress
from vellum_tools.client import cli, corpus, corpus_names, pack
from vellum_tools.ignite import client as adapter
from vellum_tools.ignite import client_corpus, client_validation, recording_references
from vellum_tools.system import exe, file_lock
from .test_client_pack import encode


def list_sources(program: Path, source: Path) -> None:
    """Write the `.d` file Cargo leaves beside a program it builds."""
    escaped = str(source).replace(" ", "\\ ")
    program.with_suffix(".d").write_text(f"{program}: {escaped}\n", encoding="utf-8")


def a_built_inspector(folder: Path) -> Path:
    """A stand-in inspector that is newer than the source it lists."""
    source: Path = folder / "inspector.rs"
    source.write_text("", encoding="utf-8")
    os.utime(source, (0, 0))
    program: Path = folder / "client"
    program.write_bytes(b"inspector-v1")
    list_sources(program, source)
    return program


def test_a_renamed_scenario_requires_a_corpus_update(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    data: Path = tmp_path / "data/client"
    data.mkdir(parents=True)
    index: Path = data / "corpus.txt"
    previous = "damping-sphere/a-sphere-counts-earlier-spells-by-its-controller"
    generated: str = "damping-sphere/a-sphere-counts-itself-as-the-third-spell"
    index.write_text(f"{previous}\n{previous}-1\nopening\n", encoding="utf-8")
    monkeypatch.chdir(tmp_path)
    monkeypatch.delenv("CARGO_TARGET_DIR", raising=False)
    monkeypatch.delenv("IGNITE_RESULTS", raising=False)
    asked: list[list[str]] = []

    def generate(
        args: list[str], *, cwd: Path, **_: object
    ) -> subprocess.CompletedProcess[str]:
        assert Path(args[0]).parent == tmp_path / "engine/target/debug"
        assert args[1] == "corpus-names"
        assert args[3] == str(data / "fixtures.json")
        assert cwd == tmp_path / "engine"
        asked.append(Path(args[2]).read_text(encoding="utf-8").splitlines())
        return subprocess.CompletedProcess(args, 0, f"{generated}\nopening\n", "")

    monkeypatch.setattr(recording_references.subprocess, "run", generate)
    assert recording_references.main(["list"]) == 0
    listed = [json.loads(line) for line in capsys.readouterr().out.splitlines()]
    check = "recording-references:damping-sphere"
    assert [entry["check"] for entry in listed] == [
        check,
        "recording-references:fixture-lines",
    ]
    assert recording_references.main(["run", check]) == 1
    # The engine is asked only for the names of the lines the check covers.
    assert asked == [[previous, f"{previous}-1"]]
    failed = json.loads(capsys.readouterr().out)
    assert failed["check"] == check
    assert failed["outcome"] == "fail"
    remedy = "run `just client corpus --update damping-sphere/`, which records only that card"
    assert failed["message"].splitlines() == [
        f"data/client/corpus.txt:1: no recording named '{previous}'; {remedy}",
        f"data/client/corpus.txt:2: no recording named '{previous}-1'; {remedy}",
    ]

    index.write_text(f"{generated}\nopening\n", encoding="utf-8")
    assert recording_references.main(["run", check]) == 0
    assert json.loads(capsys.readouterr().out) == {"check": check, "outcome": "pass"}


def test_sweep_fails_when_a_pack_has_an_unrepresented_signature(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    baseline_pack = tmp_path / "baseline.bin"
    baseline_pack.write_bytes(encode([("opening", 0, "[]")]))
    card_pack = tmp_path / "part.bin"
    card_pack.write_bytes(encode([("card/cast", 0, '[{"shape":"cast"}]')]))
    part = corpus.Part("cards_test", "test-inputs")
    inspected: list[Path] = []

    def inspect(
        _binary: Path, selected: Path, operation: str, baseline: str
    ) -> subprocess.CompletedProcess[str]:
        inspected.append(selected)
        entries = pack.read(selected.read_bytes())
        if operation == "--snapshot":
            Path(baseline).write_text(entries[0].messages())
            return subprocess.CompletedProcess[str]([], 0, "", "")
        signatures = Path(baseline).read_text()
        missing = [entry.name for entry in entries if entry.messages() != signatures]
        return subprocess.CompletedProcess[str](
            [],
            int(bool(missing)),
            json.dumps({"missing": missing, "faults": [], "tests": 2}),
            "",
        )

    monkeypatch.setattr(corpus.client_paths, "cache", lambda: tmp_path)
    monkeypatch.setattr(corpus, "parts", lambda _names: [part])
    monkeypatch.setattr(corpus.card_files, "implemented", lambda: {})
    monkeypatch.setattr(corpus, "inspect", inspect)
    monkeypatch.setattr(
        pack,
        "record",
        lambda _binary, *selection: card_pack if selection else baseline_pack,
    )
    args = ["--sweep", "--crate", part.crate]
    assert corpus.run(args, Path("client"), Path("record")) == 1
    printed = capsys.readouterr()
    assert "cards_test: 2 tests" in printed.out
    assert "card/cast" in printed.err
    assert "just client corpus --update" in printed.err
    assert corpus.run(args, Path("client"), Path("record")) == 1
    assert inspected == [baseline_pack, card_pack]


def test_exploration_lists_one_check_per_batch(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    found = corpus.Cards(
        {"cards_a": ["Bear"], "cards_b": ["Cub"]}, {"cards_a": ["Draft"]}, {"draft"}
    )
    monkeypatch.setattr(corpus, "cards_by_crate", lambda: found)
    monkeypatch.setattr(corpus, "_SWEEP_CHUNK", 1)
    monkeypatch.setattr(
        corpus, "parts", lambda names: [corpus.Part(n, f"hash-{n}") for n in names]
    )
    assert adapter.main(["client-corpus", "list"]) == 0
    names = [
        "client-corpus:cards_a/0001",
        "client-corpus:cards_a/0002",
        "client-corpus:cards_b/0001",
    ]
    assert [json.loads(line) for line in capsys.readouterr().out.splitlines()] == [
        {"check": name} for name in names
    ]
    assert adapter.main(["client-corpus", "next"]) == 0
    rows = [json.loads(line) for line in capsys.readouterr().out.splitlines()]
    assert [row["check"] for row in rows] == names
    assert len({row["digest"] for row in rows}) == len(names)


@pytest.mark.parametrize("interrupted", [False, True])
def test_exploration_reports_each_requested_batch_as_it_finishes(
    interrupted: bool, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # This test supplies its own recorder and inspector, so it needs no built programs.
    monkeypatch.setattr(adapter, "DEBUG", tmp_path)
    results: Path = tmp_path / "results.jsonl"
    monkeypatch.setenv("IGNITE_RESULTS", str(results))
    monkeypatch.setattr(
        corpus, "parts", lambda names: [corpus.Part(n, f"hash-{n}") for n in names]
    )
    monkeypatch.setattr(corpus, "_SWEEP_CHUNK", 1)
    found = corpus.Cards(
        {"cards_a": ["Bear", "Cub"]}, {"cards_a": ["Draft"]}, {"draft"}
    )
    monkeypatch.setattr(corpus, "cards_by_crate", lambda _: found)
    first_result: dict[str, str] = {
        "check": "client-corpus:cards_a/0002",
        "outcome": "pass",
    }
    monkeypatch.setattr(corpus.client_paths, "cache", lambda: tmp_path)
    monkeypatch.setattr(corpus, "baseline", lambda *_, **__: tmp_path / "signatures")

    recorded: list[tuple[str, ...]] = []

    def record(_binary: Path, switch: str, *names: str) -> Path:
        assert switch == "--cards"
        recorded.append(names)
        return tmp_path / "pack"

    def inspect(*_args: object) -> subprocess.CompletedProcess[str]:
        faults: list[str] = []
        if recorded[-1] == ("Bear",):
            assert [json.loads(line) for line in results.read_text().splitlines()] == [
                first_result
            ]
            if interrupted:
                raise OSError("interrupted")
            faults.append("client:card/cast/you/1x1: overlap")
        # The landing gate reports missing signatures for this crate.
        body = json.dumps({"missing": ["card/cast"], "faults": faults, "tests": 2})
        return subprocess.CompletedProcess([], 1, body, "")

    monkeypatch.setattr(pack, "record", record)
    monkeypatch.setattr(corpus, "inspect", inspect)
    checks = ["client-corpus:cards_a/0002", "client-corpus:cards_a/0001"]
    assert adapter.main(["client-corpus", "run", *checks]) == 1
    assert recorded == [("Cub",), ("Bear",)]
    expected = [first_result]
    if not interrupted:
        expected.append(
            {
                "check": checks[1],
                "outcome": "fail",
                "message": "1 interface or recording failure(s):\nclient:card/cast/you/1x1: overlap",
            }
        )
    assert [json.loads(line) for line in results.read_text().splitlines()] == expected


def test_exploration_skips_recording_an_unsampled_draft_batch(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    check = "client-corpus:cards_a/0001"
    results = tmp_path / "results.jsonl"
    monkeypatch.setenv("IGNITE_RESULTS", str(results))
    monkeypatch.setattr(corpus, "parts", lambda _: [corpus.Part("cards_a", "digest")])
    monkeypatch.setattr(
        corpus,
        "cards_by_crate",
        lambda _: corpus.Cards({}, {"cards_a": ["Draft"]}, {"draft"}),
    )
    monkeypatch.setattr(corpus, "sampled", lambda *_: False)
    with patch.object(pack, "record") as record:
        assert client_corpus.main(["run", check], tmp_path) == 0
        record.assert_not_called()
    assert json.loads(results.read_text()) == {"check": check, "outcome": "pass"}


def test_a_missing_signature_fails_the_sweep_only_where_nothing_else_reports_it(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(corpus, "crates", lambda: ["cards_2007", "cards_2008"])
    missing: corpus.Sweep = corpus.Sweep(missing=["card/cast"], faults=[], tests=1)
    listed = [entry.check for entry in client_corpus.coverage_list()]
    assert listed == ["client-corpus-coverage:cards_2007"]
    assert client_corpus.verdict("cards_2007", missing) == ""
    assert "card/cast" in client_corpus.verdict("cards_2008", missing)


def a_catalog(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """Three cards, two fixtures and a corpus that names one of the cards."""
    data: Path = tmp_path / "data/client"
    data.mkdir(parents=True)
    fixtures = [{"name": "arrow-player"}, {"name": "island-hop"}]
    (data / "fixtures.json").write_text(json.dumps({"fixtures": fixtures}))
    (data / "corpus.txt").write_text("arrow-player\ngone-card/play\nisland/play\n")
    cards = {name: Path(name) for name in ("Island", "Vincent Valentine", "Draft Bear")}
    monkeypatch.setattr(corpus_names.client_paths, "DATA", data)
    monkeypatch.setattr(corpus.paths, "REPO", tmp_path)
    monkeypatch.setattr(corpus.card_files, "implemented", lambda: cards)
    monkeypatch.setattr(corpus_names, "_from_store", lambda _slug: False)


def test_a_command_records_only_what_it_names(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    a_catalog(tmp_path, monkeypatch)
    named = ["corpus", "--update", "island", "arrow-", "vincent-valentine/"]
    checked = corpus_names.checked(named)
    # A card gets a slash, so that it does not also name the fixtures it starts.
    assert checked == [*named[:2], "island/", "arrow-", "vincent-valentine/"]
    assert corpus_names.card_selection(checked) == ("--names", *checked[2:])
    # A fixture prefix, and a card that is gone but still has lines to remove.
    for word in ("arrow-", "gone-card/", "story/toolkit"):
        update = ["corpus", "--update", word]
        assert corpus_names.checked(update) == update
    described = corpus_names.checked(["describe", "island/", "--moment", "play"])
    assert described == ["describe", "island", "--moment", "play"]
    assert corpus_names.card_selection(described) == ()
    assert corpus_names.card_selection(["describe", "island", "draft-bear"]) == (
        "--names",
        "island/",
        "draft-bear/",
    )
    # An update without a name, outside a cloud session, records the whole catalog.
    monkeypatch.setattr(corpus_names.system, "in_cloud", lambda: False)
    assert corpus_names.checked(["corpus", "--update"]) == ["corpus", "--update"]
    assert corpus_names.card_selection(["corpus", "--update"]) == ()


def test_a_name_that_matches_nothing_stops_the_command_before_it_builds(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    a_catalog(tmp_path, monkeypatch)
    monkeypatch.setattr(cli, "launch_program", pytest.fail)
    args = argparse.Namespace(arguments=["--update", "island", "Vincent Valentine"])
    assert cli.run_shared_client("corpus")(args) == 1
    printed = capsys.readouterr().err
    assert "'Vincent Valentine' matches no card, fixture or story" in printed
    assert "did you mean `vincent-valentine/`?" in printed


def test_a_cloud_update_without_a_name_names_the_prefixes_to_give(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    a_catalog(tmp_path, monkeypatch)
    monkeypatch.setattr(corpus_names.system, "in_cloud", lambda: True)
    with pytest.raises(ValueError, match="does not record the whole catalog") as raised:
        corpus_names.checked(["corpus", "--update"])
    remedy = "`just client corpus --update gone-card/`"
    assert remedy in str(raised.value)


def a_named_and_an_unnamed_card(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A crate of a named card that has a provisional line and forty unnamed cards without one."""
    listed: Path = tmp_path / "data/client/corpus.txt"
    listed.parent.mkdir(parents=True)
    listed.write_text("arrow-player\nnamed-bear/cast\n", encoding="utf-8")
    crate: Path = tmp_path / "cards_a" / "lea"
    crate.mkdir(parents=True)
    files: dict[str, Path] = {}
    for name in ["Named Bear", *(f"Bear {i}" for i in range(40))]:
        files[name] = crate / f"{corpus.slug(name)}.rs"
        line = "// Provisional (unread 0123456789ab, ui): x\n"
        files[name].write_text(line if name == "Named Bear" else "")
    monkeypatch.setattr(corpus.paths, "REPO", tmp_path)
    monkeypatch.setattr(corpus.card_files, "implemented", lambda **_: files)
    monkeypatch.setattr(corpus.client_paths, "cache", lambda: tmp_path)
    monkeypatch.setattr(
        corpus, "baseline", lambda *_, **__: tmp_path / "signatures.bin"
    )


@pytest.mark.parametrize("fault", [False, True])
def test_the_sweep_compares_named_cards_and_samples_the_others(
    fault: bool, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    a_named_and_an_unnamed_card(tmp_path, monkeypatch)
    part = corpus.Part("cards_a", "c" * 64)
    unnamed = sorted(
        name
        for name in (f"Bear {i}" for i in range(40))
        if corpus.sampled(part, name)
    )
    assert 0 < len(unnamed) < 20
    broke = f"client:{corpus.slug(unnamed[0])}/cast/yours/1x1: broke"
    recorded: list[tuple[str, ...]] = []

    def record(_: Path, *selection: str) -> Path:
        recorded.append(selection)
        return tmp_path / "pack"

    body = {
        "missing": [f"{corpus.slug(unnamed[0])}/cast", "named-bear/cast"],
        "faults": [broke] if fault else [],
        "tests": 2,
    }
    monkeypatch.setattr(corpus.pack, "record", record)
    monkeypatch.setattr(
        corpus,
        "inspect",
        lambda *_: subprocess.CompletedProcess([], 1, json.dumps(body), ""),
    )
    monkeypatch.setattr(corpus, "_SWEEP_CHUNK", 100)
    [(_, result)] = list(corpus.sweep([part], tmp_path, tmp_path))
    assert recorded == [("--cards", *sorted(["Named Bear", *unnamed]))]
    assert result.missing == ["named-bear/cast"]
    assert result.faults == ([broke] if fault else [])


def test_another_digest_samples_another_eighth() -> None:
    names = [f"Bear {i}" for i in range(4000)]
    first = corpus.Part("cards_a", "a" * 64)
    second = corpus.Part("cards_a", "b" * 64)
    chosen = {n for n in names if corpus.sampled(first, n)}
    assert 400 < len(chosen) < 600
    assert chosen != {n for n in names if corpus.sampled(second, n)}


def test_the_landing_gate_records_only_named_cards(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    a_named_and_an_unnamed_card(tmp_path, monkeypatch)
    selected: Path = tmp_path / "pack"
    selected.touch()
    recorded: list[tuple[str, ...]] = []

    def record(_: Path, *selection: str) -> Path:
        recorded.append(selection)
        return selected

    body = {"missing": [], "faults": [], "tests": 0}
    monkeypatch.setattr(corpus.pack, "record", record)
    monkeypatch.setattr(
        corpus,
        "inspect",
        lambda *_: subprocess.CompletedProcess([], 0, json.dumps(body), ""),
    )
    list(corpus.coverage(["cards_a"], tmp_path, tmp_path))
    assert recorded == [("--cards", "Named Bear")]


def test_an_update_adds_the_cards_of_its_prefixes_and_no_others(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    a_catalog(tmp_path, monkeypatch)
    with_prefix = ["corpus", "--update", "draft-bear/"]
    assert corpus.update_arguments(with_prefix, tmp_path, True) == with_prefix
    listing = ["corpus"]
    assert corpus.update_arguments(listing, tmp_path, False) == listing
    # Without a prefix, only the cards that the file names are refreshed.
    refresh = ["corpus", "--update"]
    unnamed: Path = tmp_path / "unnamed.txt"
    assert corpus.update_arguments(refresh, tmp_path, False) == [
        *refresh,
        f"--without={unnamed}",
    ]
    assert unnamed.read_text() == "draft-bear\nvincent-valentine\n"


def test_a_card_change_in_one_crate_invalidates_every_crate(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Each part is checked against a baseline recorded from every crate, so its digest must
    change when a card in another crate changes, and stay put when nothing does."""
    for crate in ("cards_a", "cards_b"):
        (tmp_path / "engine/cards" / crate / "set").mkdir(parents=True)
        (tmp_path / "engine/cards" / crate / "Cargo.toml").write_text("[package]\n")
        (tmp_path / "engine/cards" / crate / "set/card.rs").write_text(f"// {crate}\n")
    subprocess.run(["git", "init", "-q"], cwd=tmp_path, check=True)
    monkeypatch.setattr(corpus.paths, "REPO", tmp_path)
    monkeypatch.setattr(corpus, "CRATES", tmp_path / "engine/cards")

    before = {part.crate: part.digest for part in corpus.parts(corpus.crates())}
    assert set(before) == {"cards_a", "cards_b"}
    assert before["cards_a"] != before["cards_b"]
    assert {part.crate: part.digest for part in corpus.parts(corpus.crates())} == before
    assert corpus.parts(["cards_b"]) == [corpus.Part("cards_b", before["cards_b"])]

    (tmp_path / "engine/cards/cards_a/set/card.rs").write_text("// edited\n")
    after = {part.crate: part.digest for part in corpus.parts(corpus.crates())}
    assert after["cards_b"] != before["cards_b"]
    assert after["cards_a"] != before["cards_a"]


def test_write_atomic_text_cleans_up_temp_file_on_replace_failure(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from vellum_tools import system

    target = tmp_path / "cache.json"

    def fail_replace(_src: object, _dst: object) -> None:
        raise PermissionError("held by reader")

    monkeypatch.setattr(system.os, "replace", fail_replace)
    monkeypatch.setattr(system.time, "sleep", lambda _s: None)
    with pytest.raises(PermissionError):
        system.write_atomic_text(target, "{}")
    assert not list(tmp_path.glob("*.tmp"))


def test_sweep_writes_progress_file_when_configured(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    baseline_pack = tmp_path / "baseline.bin"
    baseline_pack.write_bytes(encode([("opening", 0, "[]")]))
    card_pack = tmp_path / "part.bin"
    card_pack.write_bytes(encode([("card/cast", 0, '[{"shape":"cast"}]')]))
    parts = [
        corpus.Part("cards_cached", "cached-digest"),
        corpus.Part("cards_fresh", "fresh-digest"),
    ]
    (tmp_path / "corpus-cached-digest.json").write_text(
        json.dumps({"missing": [], "faults": [], "tests": 1}), encoding="utf-8"
    )

    def inspect(
        _binary: Path, _selected: Path, operation: str, baseline: str
    ) -> subprocess.CompletedProcess[str]:
        if operation == "--snapshot":
            Path(baseline).write_text("snap")
            return subprocess.CompletedProcess[str]([], 0, "", "")
        return subprocess.CompletedProcess[str](
            [], 0, json.dumps({"missing": [], "faults": [], "tests": 3}), ""
        )

    monkeypatch.setattr(corpus.client_paths, "cache", lambda: tmp_path)
    monkeypatch.setattr(corpus.card_files, "implemented", lambda: {})
    monkeypatch.setattr(corpus, "inspect", inspect)
    monkeypatch.setattr(
        pack,
        "record",
        lambda _binary, *selection: card_pack if selection else baseline_pack,
    )

    monkeypatch.delenv(progress.ENV, raising=False)
    assert [
        part.crate for part, _ in corpus.sweep(parts, Path("client"), Path("record"))
    ] == [
        "cards_cached",
        "cards_fresh",
    ]
    (tmp_path / "corpus-fresh-digest.json").unlink()

    said = tmp_path / "progress.txt"
    monkeypatch.setenv(progress.ENV, str(said))
    assert [
        part.crate for part, _ in corpus.sweep(parts, Path("client"), Path("record"))
    ] == [
        "cards_cached",
        "cards_fresh",
    ]
    lines = said.read_text(encoding="utf-8").splitlines()
    assert len(lines) == 3
    assert "cards_cached" in lines[0]
    assert "baseline" in lines[1]
    assert "cards_fresh" in lines[2]


def test_a_prune_during_a_sweep_does_not_remove_its_baseline(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    cache: Path = tmp_path / "cache"
    cache.mkdir()
    selected = tmp_path / "pack.bin"
    selected.write_bytes(encode([("card/cast", 0, "[]")]))
    inspector = a_built_inspector(tmp_path)
    monkeypatch.setenv("VELLUM_CLIENT_DATA", str(tmp_path))
    against: list[Path] = []

    def inspect(
        _binary: Path, _selected: Path, operation: str, baseline: str
    ) -> subprocess.CompletedProcess[str]:
        if operation == "--snapshot":
            Path(baseline).write_bytes(b"snap")
            return subprocess.CompletedProcess[str]([], 0, "", "")
        # Another command prunes the shared cache between two crates of this sweep.
        for shared in cache.glob("corpus-signatures-*.bin"):
            shared.unlink()
        assert Path(baseline).read_bytes() == b"snap"
        against.append(Path(baseline))
        body = {"missing": [], "faults": [], "tests": 1}
        return subprocess.CompletedProcess[str]([], 0, json.dumps(body), "")

    monkeypatch.setattr(corpus.client_paths, "cache", lambda: cache)
    monkeypatch.setattr(corpus.card_files, "implemented", lambda: {})
    monkeypatch.setattr(corpus, "inspect", inspect)
    monkeypatch.setattr(pack, "record", lambda *_: selected)
    parts = [corpus.Part("cards_a", "a"), corpus.Part("cards_b", "b")]
    assert len(list(corpus.sweep(parts, inspector, Path("record")))) == 2
    # A checkpoint names its baseline by this file name, so the copy must keep the shared one.
    assert {path.name.startswith("corpus-signatures-") for path in against} == {True}


def test_sweep_reuses_cached_baseline_snapshot_across_invocations(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    baseline_pack = tmp_path / "baseline.bin"
    baseline_pack.write_bytes(encode([("opening", 0, "[]")]))
    card_pack = tmp_path / "part.bin"
    card_pack.write_bytes(encode([("card/cast", 0, "[]")]))
    inspector = a_built_inspector(tmp_path)
    monkeypatch.setenv("VELLUM_CLIENT_DATA", str(tmp_path))
    profile = tmp_path / "profiles/phone.json"
    profile.parent.mkdir()
    profile.write_text('{"windows": [[375, 647]]}')
    snapshots = 0

    def inspect(
        _binary: Path, _selected: Path, operation: str, baseline: str
    ) -> subprocess.CompletedProcess[str]:
        nonlocal snapshots
        if operation == "--snapshot":
            snapshots += 1
            Path(baseline).write_bytes(b"snap")
            return subprocess.CompletedProcess[str]([], 0, "", "")
        assert Path(baseline).read_bytes() == b"snap"
        return subprocess.CompletedProcess[str](
            [], 0, json.dumps({"missing": [], "faults": [], "tests": 2}), ""
        )

    monkeypatch.setattr(corpus.client_paths, "cache", lambda: tmp_path)
    monkeypatch.setattr(corpus.card_files, "implemented", lambda: {})
    monkeypatch.setattr(corpus, "inspect", inspect)
    monkeypatch.setattr(
        pack,
        "record",
        lambda _binary, *selection: card_pack if selection else baseline_pack,
    )

    list(corpus.sweep([corpus.Part("cards_a", "digest-a")], inspector, Path("record")))
    # The recorder marks a pack as recently used by changing its modification time.
    os.utime(baseline_pack, (1, 1))
    list(corpus.sweep([corpus.Part("cards_b", "digest-b")], inspector, Path("record")))
    assert snapshots == 1

    # Rebuilding the inspector binary invalidates the cached baseline snapshot.
    inspector.write_bytes(b"inspector-v2")
    list(corpus.sweep([corpus.Part("cards_c", "digest-c")], inspector, Path("record")))
    assert snapshots == 2

    # The inspector reads its window matrix at run time.
    profile.write_text('{"windows": [[390, 844]]}')
    list(corpus.sweep([corpus.Part("cards_d", "digest-d")], inspector, Path("record")))
    assert snapshots == 3

    # A replacement with the same name, size and timestamp must still be measured.
    original = baseline_pack.stat()
    baseline_pack.write_bytes(encode([("closing", 0, "[]")]))
    os.utime(baseline_pack, ns=(original.st_atime_ns, original.st_mtime_ns))
    list(corpus.sweep([corpus.Part("cards_e", "digest-e")], inspector, Path("record")))
    assert snapshots == 4


def test_parts_ignores_unrelated_crates_tests_and_docs(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    for rel, text in (
        ("engine/cards/cards_a/Cargo.toml", "[package]\n"),
        ("engine/cards/cards_a/set/card.rs", "// card\n"),
        ("client/crates/vellum_desktop/src/lib.rs", "// desktop\n"),
        ("client/crates/app_client/src/lib.rs", "// app\n"),
        ("client/crates/app_client/tests/all/mod.rs", "// test\n"),
        ("client/crates/app_client/AGENTS.md", "# docs\n"),
        ("engine/crates/vellum_bench/src/lib.rs", "// bench\n"),
    ):
        target = tmp_path / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
    subprocess.run(["git", "init", "-q"], cwd=tmp_path, check=True)
    monkeypatch.setattr(corpus.paths, "REPO", tmp_path)
    monkeypatch.setattr(corpus, "CRATES", tmp_path / "engine/cards")

    before = corpus.parts(["cards_a"])[0].digest

    (tmp_path / "client/crates/vellum_desktop/src/lib.rs").write_text("// changed\n")
    (tmp_path / "client/crates/app_client/tests/all/mod.rs").write_text("// changed\n")
    (tmp_path / "client/crates/app_client/AGENTS.md").write_text("# changed\n")
    (tmp_path / "engine/crates/vellum_bench/src/lib.rs").write_text("// changed\n")
    assert corpus.parts(["cards_a"])[0].digest == before

    (tmp_path / "client/crates/app_client/src/lib.rs").write_text("// changed\n")
    assert corpus.parts(["cards_a"])[0].digest != before


def test_coverage_checks_only_the_touched_crates_and_skips_the_replay(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(corpus, "crates", lambda: ["cards_a", "cards_b"])
    assert client_corpus.coverage_list() == [
        client_corpus.Listed(
            "client-corpus-coverage:cards_a",
            ["engine/cards/cards_a/**", "engine/crates/vellum_cards/src/derive/**"],
        ),
        client_corpus.Listed(
            "client-corpus-coverage:cards_b",
            ["engine/cards/cards_b/**", "engine/crates/vellum_cards/src/derive/**"],
        ),
    ]

    baseline_pack = tmp_path / "baseline.bin"
    baseline_pack.write_bytes(encode([("opening", 0, "[]")]))
    card_pack = tmp_path / "part.bin"
    card_pack.write_bytes(encode([("spell/respond", 0, "[1]")]))
    calls: list[tuple[str, ...]] = []

    def inspect(
        _binary: Path, selected: Path, *arguments: str
    ) -> subprocess.CompletedProcess[str]:
        calls.append(arguments)
        if arguments[0] == "--snapshot":
            Path(arguments[1]).write_text("baseline")
            return subprocess.CompletedProcess[str]([], 0, "", "")
        names = [entry.name for entry in pack.read(selected.read_bytes())]
        return subprocess.CompletedProcess[str](
            [], 1, json.dumps({"missing": names, "faults": [], "tests": 0}), ""
        )

    monkeypatch.setattr(corpus.client_paths, "cache", lambda: tmp_path)
    listed = tmp_path / "data" / "client" / "corpus.txt"
    listed.parent.mkdir(parents=True)
    listed.write_text("spell/old\n", encoding="utf-8")
    monkeypatch.setattr(corpus.paths, "REPO", tmp_path)
    for crate, card in (("cards_a", "spell"), ("cards_b", "other")):
        path = tmp_path / crate / "set" / f"{card}.rs"
        path.parent.mkdir(parents=True)
        path.write_text("", encoding="utf-8")
    name_reads: list[str] = []

    def name_of(path: Path, _store: object) -> str:
        name_reads.append(path.stem)
        return path.stem.title()

    implemented = corpus.card_files.implemented
    monkeypatch.setattr(
        corpus.card_files, "implemented", lambda **scope: implemented(tmp_path, **scope)
    )
    monkeypatch.setattr(
        corpus.card_files.card_store, "Store", lambda _path: nullcontext()
    )
    monkeypatch.setattr(corpus.card_files, "name_of", name_of)
    monkeypatch.setattr(corpus, "inspect", inspect)
    monkeypatch.setattr(
        pack,
        "record",
        lambda _binary, *selection: card_pack if selection else baseline_pack,
    )
    monkeypatch.setenv("IGNITE_RESULTS", str(tmp_path / "results.jsonl"))
    check = "client-corpus-coverage:cards_a"
    assert client_corpus.coverage_main(["run", check], Path("debug")) == 1
    result = json.loads((tmp_path / "results.jsonl").read_text())
    assert result["check"] == check
    assert result["outcome"] == "fail"
    assert "spell/respond" in result["message"]
    assert "just client corpus --update" in result["message"]
    # The check asks for signatures only, and a crate nobody touched is never recorded.
    assert calls[-1][-1] == "--signatures"
    assert len(calls) == 2
    # The gate looks up only the cards of the crate it checks.
    assert name_reads == ["spell"]


@pytest.mark.parametrize("change", ["generator", "corpus", "fixture"])
def test_coverage_reports_each_crate_again_after_shared_input_edit(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, change: str
) -> None:
    results = tmp_path / "results.jsonl"
    monkeypatch.setenv("IGNITE_RESULTS", str(results))
    monkeypatch.setattr(corpus.client_paths, "cache", lambda: tmp_path)
    monkeypatch.setenv("VELLUM_CLIENT_DATA", str(tmp_path))
    listed = tmp_path / "data" / "client" / "corpus.txt"
    listed.parent.mkdir(parents=True)
    listed.write_text("beta/cast\n", encoding="utf-8")
    monkeypatch.setattr(corpus.paths, "REPO", tmp_path)
    inspector = tmp_path / exe(Path("client"))
    inspector.write_bytes(b"inspector")
    profile = tmp_path / "profiles" / "phone.json"
    profile.parent.mkdir()
    profile.write_text("{}")
    cards = {"cards_a": ["Alpha"], "cards_b": ["Beta"], "cards_c": ["Gamma"]}
    monkeypatch.setattr(corpus, "crates", lambda: list(cards))
    monkeypatch.setattr(
        corpus, "cards_by_crate", lambda _crates: corpus.Cards(cards, {}, set())
    )
    generator = Path("engine/crates/vellum_cards/src/derive/cast.rs")
    checks = [
        entry.check
        for entry in client_corpus.coverage_list()
        if any(generator.match(pattern) for pattern in entry.inputs)
    ]
    assert checks == [f"client-corpus-coverage:{crate}" for crate in cards]
    snapshots: list[str] = []
    generation: int = 1

    def record(_binary: Path, *selection: str) -> Path:
        # The recorder hashes the generator sources into every pack name.
        selected_cards = selection[1:] if selection else ("baseline",)
        tag = "-".join(selected_cards)
        pack_generation = 1 if change == "fixture" else generation
        path = tmp_path / f"{tag}-{pack_generation}.bin"
        if path.exists():
            return path
        entries: list[tuple[str, int, str | None]]
        if selection:
            entries = [(f"{name.lower()}/cast", 0, "[]") for name in selected_cards]
            has_extra = "Beta" in selected_cards and (
                change != "generator" or generation == 2
            )
        else:
            entries = [("opening", 0, "[1]" if change == "fixture" else "[]")]
            has_extra = change == "corpus" and generation == 1
        if has_extra:
            entries.append(("beta/generated-2-respond", 0, "[1]"))
        if change == "fixture" and not selection:
            entries.append(("other-fixture", 0, "[]"))
        path.write_bytes(encode(entries))
        return path

    def inspect(
        _binary: Path, selected: Path, operation: str, baseline: str, *args: str
    ) -> subprocess.CompletedProcess[str]:
        entries = pack.read(selected.read_bytes())
        if operation == "--snapshot":
            snapshots.append(selected.name)
            Path(baseline).write_text(
                json.dumps([entry.messages() for entry in entries])
            )
            return subprocess.CompletedProcess[str]([], 0, "", "")
        assert (operation, *args) == ("--against", "--signatures")
        covered = json.loads(Path(baseline).read_text())
        missing = [entry.name for entry in entries if entry.messages() not in covered]
        return subprocess.CompletedProcess[str](
            [],
            int(bool(missing)),
            json.dumps({"missing": missing, "faults": [], "tests": 0}),
            "",
        )

    monkeypatch.setattr(pack, "record", record)
    monkeypatch.setattr(corpus, "inspect", inspect)
    passed = [{"check": check, "outcome": "pass"} for check in checks]
    with patch.object(
        corpus.hashlib, "file_digest", wraps=corpus.hashlib.file_digest
    ) as reads:
        assert client_corpus.coverage_main(["run", *checks], tmp_path) == 0
        assert reads.call_count == 6
        reads.reset_mock()
        assert client_corpus.coverage_main(["run", *checks], tmp_path) == 0
        # Each retry still reads each crate's selected pack. Unix also reuses the baseline input
        # digest when the pack, inspector and profile have the same file identity.
        assert reads.call_count == (6 if os.name == "nt" else 3)

    generation = 2
    expected_pack = "baseline-2.bin"
    if change == "fixture":
        expected_pack = "baseline-1.bin"
        baseline_pack = tmp_path / expected_pack
        original = baseline_pack.stat()
        baseline_pack.write_bytes(
            encode([("opening", 0, "[2]"), ("other-fixture", 0, "[]")])
        )
        os.utime(baseline_pack, ns=(original.st_atime_ns, original.st_mtime_ns))
        assert baseline_pack.stat().st_size == original.st_size
    assert client_corpus.coverage_main(["run", *checks], tmp_path) == 1
    assert snapshots == ["baseline-1.bin", expected_pack]
    assert [json.loads(line) for line in results.read_text().splitlines()] == [
        *passed,
        *passed,
        passed[0],
        {
            "check": checks[1],
            "outcome": "fail",
            "message": "1 recording(s) have signatures missing from the corpus:\n"
            "beta/generated-2-respond\nRun `just client corpus --update beta/` to add representatives.",
        },
        passed[2],
    ]


def test_coverage_reports_a_failed_crate_before_recording_the_next(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    results: Path = tmp_path / "results.jsonl"
    monkeypatch.setenv("IGNITE_RESULTS", str(results))
    monkeypatch.setattr(corpus.client_paths, "cache", lambda: tmp_path)
    listed = tmp_path / "data" / "client" / "corpus.txt"
    listed.parent.mkdir(parents=True)
    listed.write_text("delta-charm/cast\n", encoding="utf-8")
    monkeypatch.setattr(corpus.paths, "REPO", tmp_path)
    cards = {
        "cards_a": ["Alpha Bolt"],
        "cards_b": ["Beta Ritual"],
        "cards_c": [],
        "cards_d": ["Delta Charm"],
    }
    monkeypatch.setattr(
        corpus, "cards_by_crate", lambda _crates: corpus.Cards(cards, {}, set())
    )
    # Each card records one cast. Alpha's cannot be decoded, Delta's signature is new.
    recorded: list[tuple[str, ...]] = []
    compared: list[str] = []
    reported_before: list[int] = []

    def record(_binary: Path, *selection: str) -> Path:
        recorded.append(selection[1:])
        reported_before.append(
            len(results.read_text().splitlines()) if results.exists() else 0
        )
        names = [f"{corpus.slug(name)}/cast" for name in selection[1:]] or ["opening"]
        path = tmp_path / f"{len(selection)}-{names[0].replace('/', '-')}.bin"
        path.write_bytes(encode([(name, 0, "[]") for name in names]))
        return path

    def inspect(
        _binary: Path, selected: Path, operation: str, baseline: str, *_args: str
    ) -> subprocess.CompletedProcess[str]:
        if operation == "--snapshot":
            Path(baseline).write_text("snapshot")
            return subprocess.CompletedProcess[str]([], 0, "", "")
        names = [entry.name for entry in pack.read(selected.read_bytes())]
        compared.extend(names)
        verdicts = {
            "missing": [n for n in names if n != "beta-ritual/cast"],
            "faults": [f"{n} seat 0: decode error" for n in names if "alpha" in n],
            "tests": 0,
        }
        return subprocess.CompletedProcess[str]([], 1, json.dumps(verdicts), "")

    monkeypatch.setattr(pack, "record", record)
    monkeypatch.setattr(corpus, "inspect", inspect)
    checks = [f"client-corpus-coverage:{crate}" for crate in cards]
    assert client_corpus.coverage_main(["run", *checks], tmp_path) == 1
    # One shared pack used to record and compare all three cards before any verdict. Now
    # the first failure is reported with one card done.
    assert recorded == [(), ("Alpha Bolt",), ("Beta Ritual",), ("Delta Charm",)]
    assert reported_before == [0, 0, 1, 3]
    reported = [json.loads(line) for line in results.read_text().splitlines()]
    assert [entry["check"] for entry in reported] == checks
    assert [entry["outcome"] for entry in reported] == ["fail", "pass", "pass", "fail"]
    assert "alpha-bolt/cast seat 0: decode error" in reported[0]["message"]
    assert "The corpus has no recording of: alpha-bolt." in reported[0]["message"]
    assert "delta-charm/cast" in reported[3]["message"]
    assert "no recording of" not in reported[3]["message"]

    # A rerun of the failed crates alone, as the gate does to confirm them, selects the
    # same packs. It used to select a new two-card pack and compare both cards again.
    compared.clear()
    failed = [checks[0], checks[3]]
    assert client_corpus.coverage_main(["run", *failed], tmp_path) == 1
    assert compared == []
    assert [json.loads(line) for line in results.read_text().splitlines()][4:] == [
        reported[0],
        reported[3],
    ]


def test_coverage_reuses_snapshot_published_while_waiting(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    selected = tmp_path / "pack.bin"
    selected.write_bytes(encode([("opening", 0, "[]")]))
    monkeypatch.setattr(corpus.client_paths, "cache", lambda: tmp_path)
    monkeypatch.setattr(pack, "record", lambda *_args: selected)
    inspector: Path = tmp_path / "client"
    recorder: Path = tmp_path / "record"
    first: Path = tmp_path / "first"
    first.mkdir()
    snapshots: list[Path] = []

    def inspect(
        _binary: Path, _selected: Path, operation: str, baseline: str
    ) -> subprocess.CompletedProcess[str]:
        assert operation == "--snapshot"
        snapshots.append(Path(baseline).parents[1])
        Path(baseline).write_bytes(b"snapshot")
        return subprocess.CompletedProcess[str]([], 0, "", "")

    @contextmanager
    def another_batch_finishes(path: Path) -> Iterator[None]:
        # Run the other batch first so the race does not depend on thread scheduling.
        monkeypatch.setattr(corpus.system, "file_lock", file_lock)
        corpus.baseline(inspector, recorder, first)
        with file_lock(path):
            yield

    monkeypatch.setattr(corpus, "inspect", inspect)
    monkeypatch.setattr(corpus.system, "file_lock", another_batch_finishes)
    assert corpus.baseline(inspector, recorder, tmp_path).read_bytes() == b"snapshot"
    assert snapshots == [first]


@pytest.mark.parametrize("change", ["none", "digest", "snapshot", "cards"])
def test_interrupted_sweep_reuses_only_matching_chunks(
    change: str, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # Native packs order "Bear Cub" before "Bear" because '-' sorts before '/'.
    # Put those recordings on opposite sides of a chunk boundary.
    audited = ["Bear", "Bear Cub", *(f"Ant {i}" for i in range(15))]
    part: corpus.Part = corpus.Part("cards_a", "before")
    snapshot: Path = tmp_path / "corpus-signatures-first.bin"
    cache: Path = tmp_path / "resumed"
    monkeypatch.setattr(corpus.client_paths, "cache", lambda: cache)
    monkeypatch.setattr(corpus, "baseline", lambda *_, **__: snapshot)
    # Both digests sample the same draft, so only the digest changes on that retry.
    drafts = ["Z Draft 11"]
    found: corpus.Cards = corpus.Cards(
        {"cards_a": audited}, {"cards_a": drafts}, {"z-draft-11"}
    )
    monkeypatch.setattr(corpus, "cards_by_crate", lambda: found)
    recorded: list[list[str]] = []
    inspected: list[list[str]] = []
    interrupt: bool = True

    def record(_binary: Path, switch: str, *names: str) -> Path:
        assert switch == "--cards"
        recorded.append(list(names))
        selected = tmp_path / "pack"
        entries: list[tuple[str, int, str | None]] = [
            (f"{name}/cast", 0, "[]") for name in map(corpus.slug, names)
        ]
        entries.sort()
        selected.write_bytes(encode(entries))
        return selected

    def inspect(
        _binary: Path, selected: Path, operation: str, baseline: str
    ) -> subprocess.CompletedProcess[str]:
        assert (operation, baseline) == ("--against", str(snapshot))
        names = [e.name for e in pack.read(selected.read_bytes())]
        inspected.append(names)
        if len(inspected) == 2 and interrupt:
            return subprocess.CompletedProcess[str]([], 2, "", "interrupted")
        faults = [f"{n} seat 0: failed" for n in names if n == "bear/cast"]
        faults.extend(
            f"client:{n}/you/1x1: fault"
            for n in names
            if n in ("bear-cub/cast", "z-draft-11/cast")
        )
        body = {"missing": names, "faults": faults, "tests": 3 * len(names)}
        return subprocess.CompletedProcess[str]([], 1, json.dumps(body), "")

    monkeypatch.setattr(pack, "record", record)
    monkeypatch.setattr(corpus, "inspect", inspect)
    with pytest.raises(ValueError, match="interrupted"):
        list(corpus.sweep([part], tmp_path, tmp_path))
    assert not (cache / "corpus-before.json").exists()
    first, interrupted = inspected
    assert "bear-cub/cast" in first and "bear/cast" in interrupted

    if change == "digest":
        part = corpus.Part("cards_a", "after")
    elif change == "snapshot":
        snapshot = tmp_path / "corpus-signatures-second.bin"
    elif change == "cards":
        audited.append("Yak")
    interrupt = False
    recorded.clear()
    inspected.clear()
    [(completed, resumed)] = corpus.sweep([part], tmp_path, tmp_path)
    if change == "none":
        assert inspected == [interrupted]
        assert recorded == [["Bear", "Z Draft 11"]]
        assert not list(cache.glob("corpus-progress-*.json"))
    else:
        assert inspected[0] == first
        assert sorted(n for batch in recorded for n in batch) == sorted(
            audited + drafts
        )
    assert completed == part

    # The original sweep made one sorted selection and one comparison.
    cache = tmp_path / "clean"
    monkeypatch.setattr(corpus, "_SWEEP_CHUNK", 100)
    recorded.clear()
    inspected.clear()
    [(_, clean)] = corpus.sweep([part], tmp_path, tmp_path)
    assert recorded == [sorted(audited + drafts)]
    assert len(inspected) == 1
    assert resumed == clean
    assert resumed.tests == 3 * (len(audited) + 1)
    assert len(resumed.missing) == len(audited)
    assert resumed.faults == [
        "bear/cast seat 0: failed",
        "client:bear-cub/cast/you/1x1: fault",
        "client:z-draft-11/cast/you/1x1: fault",
    ]


@pytest.mark.parametrize("old", ["client", "record"])
@pytest.mark.parametrize("use_snapshot", [False, True])
def test_a_program_older_than_its_sources_stops_the_sweep(
    old: str,
    use_snapshot: bool,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    snapshot = tmp_path / "snapshot"
    monkeypatch.setenv("IGNITE_PROGRAMS", str(snapshot))
    source: Path = tmp_path / "a source.rs"
    source.write_text("fn main() {}", encoding="utf-8")
    os.utime(source, (2000, 2000))
    for name in ("client", "record"):
        program = exe(tmp_path / name)
        program.write_bytes(b"program")
        os.utime(program, (1000, 1000) if name == old else (3000, 3000))
        list_sources(program, source)
    monkeypatch.setattr(corpus.client_paths, "cache", lambda: tmp_path)
    monkeypatch.setattr(corpus, "parts", lambda _: [corpus.Part("cards_a", "digest")])
    monkeypatch.setattr(
        corpus,
        "cards_by_crate",
        lambda _: corpus.Cards({"cards_a": ["Bear"]}, {}, set()),
    )
    monkeypatch.setattr(corpus, "baseline", lambda *_, **__: tmp_path / "signatures")
    monkeypatch.setattr(pack, "record", lambda *_: tmp_path / "pack")
    monkeypatch.setattr(
        corpus,
        "inspect",
        lambda *_: subprocess.CompletedProcess(
            [], 0, json.dumps({"missing": [], "faults": [], "tests": 0}), ""
        ),
    )
    run = ["run", "client-corpus:cards_a/0001"]

    assert client_corpus.main(run, tmp_path) == 1
    assert capsys.readouterr().err.splitlines() == [
        f"client-corpus: {exe(tmp_path / old).name} is older than the sources it is built "
        "from; run `ignite test client-corpus:cards_a`, which builds first"
    ]
    assert not list(tmp_path.glob("corpus-*.json"))

    if use_snapshot:
        snapshot.mkdir()
        for name in ("client", "record"):
            exe(snapshot / name).write_bytes(b"program without a Cargo dependency file")
    else:
        os.utime(exe(tmp_path / old), (3000, 3000))
    assert client_corpus.main(run, snapshot if use_snapshot else tmp_path) == 0
    assert len(list(tmp_path.glob("corpus-*.json"))) == 1


def test_a_recording_that_cannot_be_made_fails_by_name_in_one_try(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    results: Path = tmp_path / "results.jsonl"
    monkeypatch.setenv("IGNITE_RESULTS", str(results))
    monkeypatch.setattr(corpus.client_paths, "cache", lambda: tmp_path)
    listed = tmp_path / "data" / "client" / "corpus.txt"
    listed.parent.mkdir(parents=True)
    listed.write_text("", encoding="utf-8")
    monkeypatch.setattr(corpus.paths, "REPO", tmp_path)
    cards = {"cards_a": ["Alpha"], "cards_b": ["Beta"], "cards_c": ["Gamma"]}
    monkeypatch.setattr(
        corpus, "cards_by_crate", lambda _crates: corpus.Cards(cards, {}, set())
    )

    def record(_binary: Path, *selection: str) -> Path:
        # The corpus holds a board and Alpha's cast, and neither can be made.
        names = [f"{corpus.slug(name)}/cast" for name in selection[1:]]
        entries: list[tuple[str, int, str | None]] = [
            (name, 0, None if name in ("alpha/cast", "board") else "[]")
            for name in names or ["alpha/cast", "board"]
        ]
        path = tmp_path / f"{len(selection)}-{'-'.join(selection[1:])}.bin"
        path.write_bytes(encode(entries))
        return path

    def inspect(
        _binary: Path, selected: Path, operation: str, baseline: str, *_args: str
    ) -> subprocess.CompletedProcess[str]:
        if operation == "--snapshot":
            Path(baseline).write_text("snapshot")
            return subprocess.CompletedProcess[str]([], 0, "", "")
        entries = pack.read(selected.read_bytes())
        verdicts = {
            "missing": [e.name for e in entries if e.name == "beta/cast"],
            "faults": [
                f"{e.name} seat {e.seat}: {e.why}"
                for e in entries
                if e.deflated is None
            ],
            "tests": 0,
        }
        return subprocess.CompletedProcess[str]([], 1, json.dumps(verdicts), "")

    monkeypatch.setattr(pack, "record", record)
    monkeypatch.setattr(corpus, "inspect", inspect)
    checks = [f"client-corpus-coverage:{crate}" for crate in cards]
    assert client_corpus.coverage_main(["run", *checks], tmp_path) == 1
    reported = [json.loads(line) for line in results.read_text().splitlines()]
    assert [entry["check"] for entry in reported] == checks
    assert [entry["outcome"] for entry in reported] == ["fail", "fail", "pass"]
    assert "alpha/cast seat 0: it panicked" in reported[0]["message"]
    assert "beta/cast" in reported[1]["message"]
    # A card's signature may be missing only because the baseline left a recording out.
    assert (
        "left out of the baseline: board seat 0: it panicked" in reported[1]["message"]
    )


def test_a_recorder_that_dies_fails_every_crate_with_its_message(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    results: Path = tmp_path / "results.jsonl"
    monkeypatch.setenv("IGNITE_RESULTS", str(results))
    with pytest.raises(subprocess.CalledProcessError) as raised:
        pack.record(
            Path(sys.executable),
            "-c",
            "import sys; sys.exit('record: the board `exile-cast-three` broke')",
        )

    failure: subprocess.CalledProcessError = raised.value

    def coverage(*_args: object) -> Iterator[tuple[str, corpus.Sweep]]:
        yield "cards_a", corpus.Sweep([], [], 0)
        raise failure

    monkeypatch.setattr(corpus, "coverage", coverage)
    checks = ["client-corpus-coverage:cards_a", "client-corpus-coverage:cards_b"]
    assert client_corpus.coverage_main(["run", *checks], tmp_path) == 1
    reported = [json.loads(line) for line in results.read_text().splitlines()]
    assert [(entry["check"], entry["outcome"]) for entry in reported] == [
        (checks[0], "pass"),
        (checks[1], "fail"),
    ]
    assert "`exile-cast-three` broke" in reported[1]["message"]


def test_validation_reports_a_fixture_that_cannot_be_recorded(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    made: Path = tmp_path / "pack.bin"
    made.write_bytes(
        encode([("board", 0, None), ("other", 0, None), ("sound", 0, "[]")])
    )
    asked: list[tuple[str, ...]] = []

    def record(_binary: Path, *selection: str) -> Path:
        asked.append(selection)
        return made

    monkeypatch.setattr(pack, "record", record)
    # `other` is not in the corpus, and a card's moment is its crate's to report.
    listing = {"board", "other", "sound", "alpha/cast"}
    assert client_validation.unmade_fixtures(
        tmp_path, "board\nsound\nalpha/cast\n", listing
    ) == ["board seat 0 cannot be recorded: it panicked"]
    assert asked == [(pack.RECORDINGS, "board", "sound")]
