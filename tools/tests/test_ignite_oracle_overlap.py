"""The Ignite adapter shares its core grant and oracle lock across both engines."""

from __future__ import annotations

import json
import threading
from collections.abc import Iterator
from contextlib import contextmanager, nullcontext
from dataclasses import dataclass
from pathlib import Path

import pytest

from vellum_tools import oracle_exports, oracle_runner, oracles
from vellum_tools.ignite import oracle, oracle_seeds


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
    monkeypatch.setattr(oracle, "dump", lambda *args: [scenario])
    monkeypatch.setattr(
        oracle_exports.Exports,
        "prepare",
        lambda *args: oracle_exports.Exports([], [], []),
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
    monkeypatch.setattr(oracle, "dump", lambda *args: [scenario])
    monkeypatch.setattr(
        oracle_exports.Exports,
        "prepare",
        lambda *args: oracle_exports.Exports([], [], []),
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
        _repo: Path, _count: int, _seed: int, names: list[str]
    ) -> list[dict[str, object]]:
        seeds = [int(name.rpartition(" ")[2]) for name in names]
        if panics & set(seeds):
            raise RuntimeError(
                "dump failed:\nthread 'main' panicked at state.rs:589:9:\nread while dirty"
            )
        found: list[dict[str, object]] = []
        for s in seeds:
            found.append({"card": "Generated", "name": f"Generated {s}"})
        return found

    @dataclass
    class Prepared:
        entries: list[dict[str, object]]

        def only(self, entries: list[dict[str, object]]) -> Prepared:
            return Prepared(entries)

    def play(engine: str, prepared: Prepared) -> dict[str, object]:
        runs.append((engine, len(prepared.entries)))
        return {"scenarios": [{**e, "status": "pass"} for e in prepared.entries]}

    monkeypatch.setattr(oracle, "dump", dump)
    monkeypatch.setattr(
        oracle_exports.Exports, "prepare", lambda entries, *_: Prepared(entries)
    )
    monkeypatch.setattr(oracles, "check_xmage", lambda p, *_: play("xmage", p))
    monkeypatch.setattr(oracles, "check_forge", lambda p, *_: play("forge", p))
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
