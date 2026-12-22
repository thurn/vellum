"""The Ignite adapter shares its core grant and oracle lock across both engines."""

from __future__ import annotations

import json
import threading
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

import pytest

from vellum_tools import oracle_exports, oracle_runner, oracles
from vellum_tools.ignite import oracle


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
