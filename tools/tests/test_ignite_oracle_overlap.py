"""The Ignite adapter shares its core grant and oracle lock across both engines."""

from __future__ import annotations

import json
import subprocess
import threading
from collections.abc import Callable, Iterator, Mapping, Sequence
from contextlib import contextmanager, nullcontext
from pathlib import Path

import pytest

from vellum_tools import oracle_exports, oracle_runner, oracles
from vellum_tools.ignite import oracle, oracle_seeds


def fake_named_dump(
    monkeypatch: pytest.MonkeyPatch, entries: Sequence[Mapping[str, object]]
) -> None:
    """The scenarios a run of regression checks dumps."""
    monkeypatch.setattr(
        oracle.oracle_listing,
        "named_dump",
        lambda *_: ("exporter", [json.dumps(entry).encode() for entry in entries]),
    )


@pytest.mark.parametrize(
    ("cores", "xmage_error", "xmage_outcome"),
    [
        pytest.param(1, None, "pass", id="one-core"),
        pytest.param(2, None, "pass", id="two-cores"),
        pytest.param(
            2,
            oracle_runner.HarnessCompileError("XMage", "error: invalid harness"),
            "fail",
            id="compile-error",
        ),
        pytest.param(
            2, oracles.StepFailed("XMage did not run"), None, id="step-failed"
        ),
    ],
)
def test_run_checks_respects_the_core_grant(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    cores: int,
    xmage_error: Exception | None,
    xmage_outcome: str | None,
) -> None:
    monkeypatch.delenv("IGNITE_CORES_FILE", raising=False)
    monkeypatch.setenv("IGNITE_CORES", str(cores))
    scenario: dict[str, object] = {"card": "Ponder", "name": "draws", "status": "pass"}
    fake_named_dump(monkeypatch, [scenario])
    monkeypatch.setattr(
        oracle_exports.Exports,
        "prepare",
        lambda *args, **kwargs: oracle_exports.Exports([], [], []),
    )
    monkeypatch.setattr(oracles, "require_built", lambda: None)
    monkeypatch.setattr(oracles, "root", lambda: tmp_path)
    monkeypatch.setattr(oracles, "log_dir", lambda: tmp_path)

    locked: threading.Event = threading.Event()
    # Both engines must enter before either can return. The timeout only catches a hang.
    barrier: threading.Barrier = threading.Barrier(2, timeout=10)
    caller: int = threading.get_ident()
    completed: dict[str, threading.Event] = {
        "xmage": threading.Event(),
        "forge": threading.Event(),
    }

    @contextmanager
    def oracle_lock() -> Iterator[None]:
        locked.set()
        try:
            yield
            assert all(engine.is_set() for engine in completed.values())
        finally:
            locked.clear()

    def play(engine: str) -> dict[str, object]:
        assert locked.is_set()
        if cores == 2:
            barrier.wait()
        else:
            assert threading.get_ident() == caller
        completed[engine].set()
        if engine == "xmage" and xmage_error is not None:
            raise xmage_error
        return {"scenarios": [dict(scenario)]}

    monkeypatch.setattr(oracles, "locked", oracle_lock)
    monkeypatch.setattr(oracles, "check_xmage", lambda *args: play("xmage"))
    monkeypatch.setattr(oracles, "check_forge", lambda *args: play("forge"))
    xmage = oracle.check_name("oracle", scenario, "xmage")
    forge = oracle.check_name("oracle", scenario, "forge")
    results = tmp_path / "results.jsonl"

    oracle.run_checks("oracle", [xmage, forge], tmp_path, results)

    lines = [json.loads(line) for line in results.read_text().splitlines()]
    expected = {forge: "pass"}
    if xmage_outcome is not None:
        expected[xmage] = xmage_outcome
    assert len(lines) == len(expected)
    assert {line["check"]: line["outcome"] for line in lines} == expected


def test_a_rerun_of_an_unchanged_scenario_fails_on_a_changed_oracle_result(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    """The listing saves its dump, but no verdict is kept: each run plays the oracle."""
    monkeypatch.delenv("IGNITE_CORES_FILE", raising=False)
    monkeypatch.setenv("IGNITE_CORES", "1")
    scenario: dict[str, object] = {"card": "Ponder", "name": "draws"}
    fake_named_dump(monkeypatch, [scenario])
    monkeypatch.setattr(
        oracle_exports.Exports,
        "prepare",
        lambda *args, **kwargs: oracle_exports.Exports([], [], []),
    )
    monkeypatch.setattr(oracles, "require_built", lambda: None)
    monkeypatch.setattr(oracles, "root", lambda: tmp_path)
    monkeypatch.setattr(oracles, "log_dir", lambda: tmp_path)
    monkeypatch.setattr(oracles, "locked", nullcontext)
    check = oracle.check_name("oracle", scenario, "forge")
    results = tmp_path / "results.jsonl"

    for status in ["pass", "fail"]:
        result: dict[str, object] = {"scenarios": [{**scenario, "status": status}]}
        monkeypatch.setattr(oracles, "check_forge", lambda *args, r=result: r)
        oracle.run_checks("oracle", [check], tmp_path, results)

    lines = [json.loads(line) for line in results.read_text().splitlines()]
    assert [line["outcome"] for line in lines] == ["pass", "fail"]


def stub_exports(monkeypatch: pytest.MonkeyPatch) -> None:
    """Keep preparation, method numbering and rendering, without needing the card store."""
    monkeypatch.setattr(oracle_exports.xmage_java.Faces, "load", lambda *_: None)
    monkeypatch.setattr(oracle_exports.xmage_java, "xmage_cards", lambda _: set())
    monkeypatch.setattr(
        oracle_exports.forge, "export", lambda entries, _: (entries, [])
    )

    def export(
        entry: dict[str, object], index: int, *_args: object
    ) -> oracle_exports.xmage_java.Export:
        name = str(entry["name"])
        return oracle_exports.xmage_java.Export(
            str(entry["card"]),
            name,
            oracle_exports.xmage_java.method_name(index, name),
            body=[str(entry.get("body", ""))],
        )

    monkeypatch.setattr(oracle_exports.xmage_export, "_export_one", export)


def test_narrowing_either_engine_reuses_unchanged_xmage_classes(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    monkeypatch.delenv("IGNITE_CORES_FILE", raising=False)
    monkeypatch.setenv("IGNITE_CORES", "1")
    monkeypatch.setattr(oracles, "require_built", lambda: None)
    monkeypatch.setattr(oracles, "root", lambda: tmp_path)
    monkeypatch.setattr(oracles, "log_dir", lambda: tmp_path)
    monkeypatch.setattr(oracles, "locked", nullcontext)
    stub_exports(monkeypatch)
    base = tmp_path / "VellumScenarioTest.java"
    base.write_text("class VellumScenarioTest {}")
    monkeypatch.setattr(oracle_runner.xmage_java, "BASE", base)
    first = {"card": "Ponder", "name": "first"}
    shared: dict[str, object] = {"card": "Ponder", "name": "second"}
    fake_named_dump(monkeypatch, [first, shared])
    compiled: set[str] = set()
    played: list[str] = []

    def xmage(batch: oracle_exports.Exports, log: Path) -> dict[str, object]:
        src = tmp_path / "src"
        classes = oracle_runner.write_xmage_tests(
            batch.xmage, src, batch.separate_classes
        )
        assert len(classes) == len(batch.xmage)
        rows = []
        for name, export in zip(classes, batch.xmage, strict=True):
            source = src / f"{name}.java"
            assert f"public void {export.method}()" in source.read_text()
            compiled.add(oracle_runner.class_cache_key(source, "xmage"))
            played.append(export.scenario)
            rows.append(
                {"card": export.card, "name": export.scenario, "status": "pass"}
            )
        return {"scenarios": rows}

    def forge(batch: oracle_exports.Exports, *_: object) -> dict[str, object]:
        [scenario] = batch.forge
        played.append(str(scenario["name"]))
        return {"scenarios": [{**scenario, "status": "fail", "failure": "life 18"}]}

    monkeypatch.setattr(oracles, "check_xmage", xmage)
    monkeypatch.setattr(oracles, "check_forge", forge)
    x = oracle.check_name("oracle", shared, "xmage")
    results = tmp_path / "results"
    oracle.run_checks(
        "oracle", [oracle.check_name("oracle", first, "xmage"), x], tmp_path, results
    )
    assert played == ["first", "second"]
    assert len(compiled) == 2
    played.clear()
    for entry in [first, shared]:
        f = oracle.check_name("oracle", entry, "forge")
        results.write_text("")
        oracle.run_checks("oracle", [x, f], tmp_path, results)
        assert [json.loads(line) for line in results.read_text().splitlines()] == [
            {"check": x, "outcome": "pass"},
            {"check": f, "outcome": "fail", "message": "life 18"},
        ]
    assert played == ["second", "first", "second", "second"]
    assert len(compiled) == 2
    shared["body"] = "assertTrue(false);"
    oracle.run_checks("oracle", [x], tmp_path, results)
    assert len(compiled) == 3


def test_listing_warms_compatible_paired_batches(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    monkeypatch.delenv("IGNITE_CORES_FILE", raising=False)
    monkeypatch.setenv("IGNITE_CORES", "1")
    repo: Path = tmp_path / "repo"
    manifest = repo / "ignite/checks/oracle.toml"
    manifest.parent.mkdir(parents=True)
    manifest.write_text("[family.oracle]\ndigest_inputs = []\n")
    (repo / "data").mkdir()
    for name in ("divergences", "unconfirmed", "exporter-gaps"):
        (repo / "data" / f"oracle-{name}.json").write_text("[]")
    harness = repo / oracle.ENGINE_SIDES["forge"][0]
    harness.parent.mkdir(parents=True)
    harness.write_text("class ForgeHarness {}")
    monkeypatch.setattr(oracles, "require_built", lambda: None)
    monkeypatch.setattr(oracles, "root", lambda: tmp_path)
    monkeypatch.setattr(oracles, "log_dir", lambda: tmp_path)
    monkeypatch.setattr(oracles, "locked", nullcontext)

    first: dict[str, object] = {
        "card": "Ponder",
        "name": "first",
        "setup": {"players": [{"hand": ["Ponder"]}]},
        "body": "assertTrue(true);",
    }
    second = {**first, "name": "second", "body": "assertTrue(false);"}
    entries = [first, second]
    # The real dump compiles its scenarios in, so an edit to one is a new build.
    program: Path = tmp_path / "vellum_scenario"
    program.write_text("first build")
    monkeypatch.setattr(oracle, "binary", lambda _: program)
    monkeypatch.setattr(
        oracle,
        "dump_lines",
        lambda *_: [f"{json.dumps(e)}\n".encode() for e in entries],
    )
    stub_exports(monkeypatch)
    monkeypatch.setattr(oracle, "xmage_cards", set)
    export_java: Callable[
        [dict[str, object], int, oracle_exports.xmage_java.Faces, set[str], bool],
        oracle_exports.xmage_java.Export,
    ] = oracle_exports.xmage_export._export_one
    calls: list[tuple[str, object]] = []

    def xmage_export(
        entry: dict[str, object],
        index: int,
        faces: oracle_exports.xmage_java.Faces,
        known: set[str],
        classify_failures: bool = False,
    ) -> oracle_exports.xmage_java.Export:
        calls.append(("xmage", entry["name"]))
        return export_java(entry, index, faces, known, classify_failures)

    def forge_export(
        part: list[dict[str, object]], *_: object, **__: object
    ) -> tuple[list[dict[str, object]], list[dict[str, object]]]:
        calls.extend(("forge", e["name"]) for e in part)
        return part, []

    monkeypatch.setattr(oracle_exports.xmage_export, "_export_one", xmage_export)
    monkeypatch.setattr(oracle_exports.forge, "export", forge_export)

    def outcome(entry: dict[str, object], body: object) -> dict[str, object]:
        if body == "assertTrue(false);":
            return {**entry, "status": "fail", "failure": "assertion failed"}
        return {**entry, "status": "pass"}

    methods: list[str] = []

    def xmage_run(batch: oracle_exports.Exports, _: Path) -> dict[str, object]:
        methods.extend(e.method for e in batch.xmage)
        return {
            "scenarios": [
                outcome({"card": e.card, "name": e.scenario}, e.body[0])
                for e in batch.xmage
            ]
        }

    def forge_run(batch: oracle_exports.Exports, *_: object) -> dict[str, object]:
        return {"scenarios": [outcome(e, e["body"]) for e in batch.forge]}

    monkeypatch.setattr(oracles, "check_xmage", xmage_run)
    monkeypatch.setattr(oracles, "check_forge", forge_run)

    def cache(name: str) -> None:
        monkeypatch.setattr(oracle.oracle_listing, "path", lambda: tmp_path / name)

    def run(xmage: dict[str, object], forge: dict[str, object]) -> list[dict[str, str]]:
        results = tmp_path / "results.jsonl"
        results.write_text("")
        names = [
            oracle.check_name("oracle", xmage, "xmage"),
            oracle.check_name("oracle", forge, "forge"),
        ]
        oracle.run_checks("oracle", names, repo, results)
        return [json.loads(line) for line in results.read_text().splitlines()]

    cache("cold-list.sqlite")
    assert len(oracle.list_checks("oracle", repo, groups=["Ponder"])) == 4
    cache("cold-first.sqlite")
    cold_first = run(first, second)
    cache("cold-second.sqlite")
    cold_second = run(first, first)
    assert len(calls) == 8
    assert [line["outcome"] for line in cold_first] == ["pass", "fail"]
    assert [line["outcome"] for line in cold_second] == ["pass", "pass"]

    calls.clear()
    cache("shared.sqlite")
    oracle.list_checks("oracle", repo, groups=["Ponder"])
    assert run(first, second) == cold_first
    assert run(first, first) == cold_second
    assert len(calls) == 4

    calls.clear()
    harness.write_text("class ChangedForgeHarness {}")
    assert run(first, second) == cold_first
    assert calls == [("forge", "second")]

    # The second method keeps its number and prepared input even on its own.
    calls.clear()
    assert [line["outcome"] for line in run(second, second)] == ["fail", "fail"]
    assert calls == []
    assert methods[-1] == "s02_second"

    # The same label now has a different expected result. A fresh export must
    # reach both engines even though the request still names only this scenario.
    second["body"] = "assertTrue(true);"
    program.write_text("changed second")
    assert [line["outcome"] for line in run(second, second)] == ["pass", "pass"]
    assert calls == [("xmage", "second"), ("forge", "second")]

    calls.clear()
    first["body"] = "assertTrue(false);"
    program.write_text("second build")
    assert [line["outcome"] for line in run(first, first)] == ["fail", "fail"]
    assert calls == [("xmage", "first"), ("forge", "first")]


def random_scenarios(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, cores: int, panics: set[int]
) -> tuple[list[tuple[str, int]], Path]:
    """Stubs out the oracles for random scenarios, one per seed; dumping a seed of `panics`
    panics. Returns the engine and size of each run, and the results file."""
    monkeypatch.delenv("IGNITE_CORES_FILE", raising=False)
    monkeypatch.setenv("IGNITE_CORES", str(cores))
    monkeypatch.setattr(oracles, "require_built", lambda: None)
    monkeypatch.setattr(oracles, "root", lambda: tmp_path)
    monkeypatch.setattr(oracles, "log_dir", lambda: tmp_path)
    monkeypatch.setattr(oracles, "locked", nullcontext)
    runs: list[tuple[str, int]] = []

    def dump(
        _repo: Path, _count: int, _seed: int, names: list[str], *, checkpoints: bool
    ) -> list[dict[str, object]]:
        assert checkpoints
        seeds = [int(name.rpartition(" ")[2]) for name in names]
        if panics & set(seeds):
            raise RuntimeError(
                "dump failed:\nthread 'main' panicked at state.rs:589:9:\nread while dirty"
            )
        found: list[dict[str, object]] = []
        for s in seeds:
            found.append({"card": "Generated", "name": f"Generated {s}"})
        return found

    def play(engine: str, entries: list[dict[str, object]]) -> dict[str, object]:
        runs.append((engine, len(entries)))
        return {"scenarios": [{**e, "status": "pass"} for e in entries]}

    monkeypatch.setattr(oracle, "dump", dump)
    stub_exports(monkeypatch)
    monkeypatch.setattr(
        oracles,
        "check_xmage",
        lambda p, *_: play(
            "xmage", [{"card": e.card, "name": e.scenario} for e in p.xmage]
        ),
    )
    monkeypatch.setattr(oracles, "check_forge", lambda p, *_: play("forge", p.forge))
    return runs, tmp_path / "results.jsonl"


def test_a_large_random_batch_is_played_in_chunks(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    runs, results = random_scenarios(monkeypatch, tmp_path, 4, set())
    names = [
        f"oracle-generated:{seed}/{engine}"
        for seed in range(1, 601)
        for engine in oracle.ENGINES
    ]
    oracle.run_checks("oracle-generated", names, tmp_path, results)
    assert sorted(runs) == [("forge", 200)] * 3 + [("xmage", 200)] * 3
    lines = [json.loads(line) for line in results.read_text().splitlines()]
    assert sorted(line["check"] for line in lines) == sorted(names)


def test_generated_xmage_scenarios_have_separate_constant_pools(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    _, results = random_scenarios(monkeypatch, tmp_path, 1, set())
    sources: Path = tmp_path / "java"

    def check_xmage(prepared: oracle_exports.Exports, _log: Path) -> dict[str, object]:
        classes = oracle_runner.write_xmage_tests(
            prepared.xmage, sources, prepared.separate_classes
        )
        assert len(classes) == len(prepared.xmage) == 3
        assert all(
            (sources / f"{name}.java").read_text().count("@Test") == 1
            for name in classes
        )
        return {
            "scenarios": [
                {"card": e.card, "name": e.scenario, "status": "pass"}
                for e in prepared.xmage
            ]
        }

    monkeypatch.setattr(oracles, "check_xmage", check_xmage)
    names = [f"oracle-generated:{seed}/xmage" for seed in range(1, 4)]
    oracle.run_checks("oracle-generated", names, tmp_path, results)
    assert [
        json.loads(line)["outcome"] for line in results.read_text().splitlines()
    ] == [
        "pass",
        "pass",
        "pass",
    ]


def test_retry_chunks_only_the_checks_still_needed_by_each_engine(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    runs, results = random_scenarios(monkeypatch, tmp_path, 2, set())
    names = [f"oracle-generated:{seed}/xmage" for seed in range(1, 257)]
    names.append("oracle-generated:257/forge")
    oracle.run_checks("oracle-generated", names, tmp_path, results)
    assert sorted(runs) == [("forge", 1), ("xmage", 256)]
    assert sorted(
        json.loads(row)["check"] for row in results.read_text().splitlines()
    ) == sorted(names)


def test_forge_needs_no_jvm_when_every_export_was_refused(tmp_path: Path) -> None:
    refused: dict[str, object] = {
        "card": "Ponder",
        "name": "draws",
        "reason": "shared library",
    }
    result = oracles.check_forge(oracle_exports.Exports([], [], [refused]), tmp_path)
    assert result["scenarios"] == [{**refused, "status": "unsupported"}]


def test_forge_cannot_report_a_previous_batch_when_the_output_is_missing(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    results = tmp_path / "results.json"
    results.write_text('[{"status": "pass"}]')
    (tmp_path / "classes.jar").write_bytes(b"jar")
    monkeypatch.setattr(oracle_runner, "compile_forge_harness", lambda *_: None)
    monkeypatch.setattr(
        oracle_runner.subprocess,
        "run",
        lambda cmd, **kw: subprocess.CompletedProcess(cmd, 0),
    )
    with pytest.raises(RuntimeError, match="wrote no results"):
        oracle_runner.run_forge_harness(
            tmp_path,
            tmp_path / "forge.jar",
            tmp_path / "classes",
            tmp_path,
            tmp_path / "scenarios.json",
            results,
            tmp_path / "log",
            tmp_path / "forge.jsa",
        )


def test_a_database_fault_leaves_only_the_affected_engine_incomplete(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    _, results = random_scenarios(monkeypatch, tmp_path, 2, set())
    problem: str = "XMage could not load its card database"

    def unavailable(*_args: object) -> dict[str, object]:
        raise oracles.StepFailed(problem)

    monkeypatch.setattr(oracles, "check_xmage", unavailable)
    names = [f"oracle-generated:7/{engine}" for engine in oracle.ENGINES]
    oracle.run_checks("oracle-generated", names, tmp_path, results)
    verdicts = [json.loads(text) for text in results.read_text().splitlines()]
    lines = {line["check"]: line for line in verdicts}
    assert lines[names[0]] == {
        "check": names[0],
        "outcome": "incomplete",
        "message": problem,
    }
    assert lines[names[1]]["outcome"] == "pass"


def test_a_seed_that_panics_the_engine_fails_alone(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    _, results = random_scenarios(monkeypatch, tmp_path, 2, {7})
    names = [f"oracle-generated:{seed}/xmage" for seed in range(1, 101)]
    oracle.run_checks("oracle-generated", names, tmp_path, results)
    lines = [json.loads(line) for line in results.read_text().splitlines()]
    assert sorted(line["check"] for line in lines) == sorted(names)
    failed = [line for line in lines if line["outcome"] == "fail"]
    assert [line["check"] for line in failed] == ["oracle-generated:7/xmage"]
    assert "read while dirty" in failed[0]["message"]


def test_next_yields_as_many_random_checks_as_ignite_wants() -> None:
    assert oracle_seeds.batch_seeds({}) == oracle_seeds.BATCH
    assert oracle_seeds.batch_seeds({oracle_seeds.WANTED_ENV: "5001"}) == 2501
    assert (
        oracle_seeds.batch_seeds({oracle_seeds.WANTED_ENV: "3"}) == oracle_seeds.BATCH
    )
