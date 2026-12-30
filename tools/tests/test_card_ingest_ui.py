"""The `ui` step of `card ingest`, with its builds, `script` checks and interface sweep faked,
and the interface corpus's handling of drafts: left out of `--update`, not reported missing, and
sampled one in eight by the nightly sweep."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import threading
from collections.abc import Callable, Iterator
from contextlib import AbstractContextManager, ExitStack, contextmanager
from pathlib import Path
from types import SimpleNamespace

import pytest

from vellum_tools import cache_prune, draft, paths, system
from vellum_tools import card as card_tools
from vellum_tools.card_ingest import baseline_cache, checkpoint_inputs, driver
from vellum_tools.card_ingest.report import InfrastructureError, Report
from vellum_tools.card_ingest.steps import ui
from vellum_tools.card_ingest.steps.ui import baseline as ui_baseline
from vellum_tools.card_ingest.steps.ui import swept as ui_sweep
from vellum_tools.client import corpus

from .test_card_ingest import commands, lea, sources
from .test_card_ingest_checkpoint import args, cache, commit, run
from .test_client_pack import encode

PASSING = "Kept Bear"
SCRIPTED = "Panicking Bear"
UNMOVED = "Still Bear"
CRAMPED = "Cramped Bear"


class Fakes:
    """Stands in for the step's builds and runs. Each card's checks and recordings do what its
    name says."""

    def __init__(self) -> None:
        self.recorded: list[list[str]] = []

    @staticmethod
    def listed(slugs: list[str]) -> list[str]:
        return [
            f"script:{slug}/cast/{seat}"
            for slug in slugs
            if slug != "still-bear"
            for seat in ("yours", "theirs")
        ]

    @staticmethod
    def ran(checks: list[str]) -> dict[str, ui.Result]:
        return {
            check: (
                ui.Result("fail", "panicking-bear: Panicking Bear left the stack twice")
                if check.startswith("script:panicking-bear/")
                else ui.Result("pass")
            )
            for check in checks
        }

    def swept(
        self, names: list[str], signatures: Path | None = None, measure: object = None
    ) -> ui.Layout:
        self.recorded.append(sorted(names))
        faults = (
            [
                "client:cramped-bear/cast/yours/375x647: 2 fault(s), first overlap at 120 ms: "
                "the hand covers the stack"
            ]
            if CRAMPED in names
            else []
        )
        missing = [f"{ui.script.slug(n)}/cast" for n in names]
        return ui.Layout(corpus.Sweep(missing, faults, 4 * len(names)), 2 * len(names))


@pytest.fixture
def fakes(monkeypatch: pytest.MonkeyPatch) -> Fakes:
    fake: Fakes = Fakes()
    monkeypatch.setattr(ui, "build", lambda: "")
    monkeypatch.setattr(ui, "listed", fake.listed)
    monkeypatch.setattr(ui, "ran", fake.ran)
    monkeypatch.setattr(ui, "swept", fake.swept)
    return fake


def card(tmp_path: Path, name: str) -> driver.Card:
    path = tmp_path / f"{name.lower().replace(' ', '_')}.rs"
    path.write_text("")
    return driver.Card(name, path, "cards_1993", draft.Draft("x"), {"name": name})


def failures(report: Report) -> dict[str, list[str]]:
    """The buckets of all that the step found, debts included."""
    return {
        name: [str(f["bucket"]) for f in found]
        for name in report.failures
        if (found := [*report.failures[name], *report.debts_of(name)])
    }


@pytest.fixture
def clocks(monkeypatch: pytest.MonkeyPatch) -> list[float]:
    """The fake subprocesses advance CPU and elapsed seconds independently."""
    times = [0.0, 0.0]
    monkeypatch.setattr(ui, "cpu_seconds", lambda: times[0])
    monkeypatch.setattr(ui, "time", SimpleNamespace(monotonic=lambda: times[1]))
    return times


def test_the_step_rejects_failing_moments_missing_moments_and_faults(
    tmp_path: Path, fakes: Fakes, clocks: list[float]
) -> None:
    cards = [card(tmp_path, n) for n in (PASSING, SCRIPTED, UNMOVED, CRAMPED)]
    report = Report(["cards_1993"])
    passed = ui.STEP.run(cards, report, measure=False)
    assert [c.name for c in passed] == [PASSING]
    assert failures(report) == {
        SCRIPTED: ["script:<card>: <card> left the stack twice"],
        UNMOVED: ["script:no-moments"],
        CRAMPED: ["layout:overlap"],
    }
    # Only the cards whose moments passed are recorded, and missing signatures are ignored.
    assert fakes.recorded == [sorted([PASSING, CRAMPED])]
    assert report.notes["ui"] == {
        "moments": 6,
        "recordings": 4,
        "tests": 8,
        "cpu_seconds": 0.0,
        "stages": {
            name: {"cpu_ms": 0, "elapsed_ms": 0}
            for name in ("listing", "script", "recording", "inspection")
        },
    }


@pytest.mark.parametrize("measure", [False, True])
def test_decision_stall_rejects_only_its_card_without_replaying_it(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, measure: bool
) -> None:
    # Use the real script listing and verdict cache. Only the CLI and inspector are fake.
    binary = tmp_path / "vellum_cli"
    binary.touch()
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    monkeypatch.setattr(paths, "REPO", tmp_path)
    monkeypatch.setattr(ui.script, "binary", lambda root: binary)
    calls: list[list[str]] = []

    class FakeProcess:
        def __init__(self, args: list[str], **kwargs: object) -> None:
            calls.append(args[1:])
            self.stdout = iter(
                [
                    "digest tundra / start / yours abc\n",
                    "digest tundra / start / theirs def\n",
                    "played tundra\n",
                    "digest chain-of-acid / indestructible-target / yours 123\n",
                    "panic chain-of-acid / indestructible-target / yours decisionsPerTurn\n",
                    "played chain-of-acid\n",
                ]
            )
            self.returncode = 0

        def __enter__(self) -> FakeProcess:
            return self

        def __exit__(self, *args: object) -> None:
            return None

        def kill(self) -> None:
            return None

    fake = Fakes()
    monkeypatch.setattr(
        ui.script,
        "subprocess",
        SimpleNamespace(Popen=FakeProcess, PIPE=subprocess.PIPE),
    )
    monkeypatch.setattr(ui, "build", lambda: "")
    monkeypatch.setattr(ui, "swept", fake.swept)
    cards = [card(tmp_path, n) for n in ("Chain of Acid", "Tundra")]
    report = Report(["cards_1993"], measure=measure)
    passed = ui.STEP.run(cards, report, measure=measure)
    assert calls == [["specs-check", "--digests", "chain-of-acid", "tundra"]]
    assert failures(report) == {"Chain of Acid": ["script:decisionsPerTurn"]}
    assert fake.recorded == [["Tundra"]]
    assert [c.name for c in passed] == ["Tundra"]


def test_measure_records_every_card(tmp_path: Path, fakes: Fakes) -> None:
    cards = [card(tmp_path, n) for n in (PASSING, SCRIPTED, CRAMPED)]
    report = Report(["cards_1993"], measure=True)
    ui.STEP.run(cards, report, measure=True)
    assert fakes.recorded == [sorted([PASSING, SCRIPTED, CRAMPED])]


def test_measure_skips_cards_with_no_spec_moments(tmp_path: Path, fakes: Fakes) -> None:
    cards = [card(tmp_path, n) for n in (PASSING, SCRIPTED, UNMOVED, CRAMPED)]
    report = Report(["cards_1993"], measure=True)
    ui.STEP.run(cards, report, measure=True)
    assert fakes.recorded == [sorted([PASSING, SCRIPTED, CRAMPED])]
    assert failures(report)[UNMOVED] == ["script:no-moments"]


def test_measure_completes_when_no_card_has_spec_moments(
    tmp_path: Path, fakes: Fakes, clocks: list[float]
) -> None:
    cards = [card(tmp_path, UNMOVED)]
    report = Report(["cards_1993"], measure=True)
    passed = ui.STEP.run(cards, report, measure=True)
    assert passed == []
    assert fakes.recorded == []
    assert failures(report) == {UNMOVED: ["script:no-moments"]}
    assert report.notes["ui"] == {
        "moments": 0,
        "recordings": 0,
        "tests": 0,
        "cpu_seconds": 0.0,
        "stages": {
            name: {"cpu_ms": 0, "elapsed_ms": 0}
            for name in ("listing", "script", "recording", "inspection")
        },
    }


def test_ui_costs_include_retries_but_counts_only_include_finished_sweeps(
    tmp_path: Path, fakes: Fakes, clocks: list[float], monkeypatch: pytest.MonkeyPatch
) -> None:
    def build() -> str:
        clocks[:] = [50.0, 20.0]
        return ""

    def listed(slugs: list[str]) -> list[str]:
        clocks[0] += 1
        clocks[1] += 0.5
        return fakes.listed(slugs)

    def ran(checks: list[str]) -> dict[str, ui.Result]:
        clocks[0] += 0.125
        clocks[1] += 0.25
        return fakes.ran(checks)

    def record(_: Path, selection: str, *names: str) -> Path:
        clocks[0] += 2
        clocks[1] += 1
        selected = tmp_path / "pack"
        selected.write_bytes(
            encode([(name, seat, "[]") for name in names for seat in (0, 1)])
        )
        return selected

    attempts = 0

    def inspect(
        _: Path, selected: Path, *args: str
    ) -> subprocess.CompletedProcess[str]:
        nonlocal attempts
        attempts += 1
        clocks[0] += 3
        clocks[1] += 2
        if attempts == 1:
            raise ValueError("combined inspection failed")
        body = {"missing": [], "faults": [], "tests": 4}
        return subprocess.CompletedProcess([], 0, json.dumps(body), "")

    monkeypatch.setattr(ui, "build", build)
    monkeypatch.setattr(ui, "listed", listed)
    monkeypatch.setattr(ui, "ran", ran)
    monkeypatch.setattr(ui, "swept", ui_sweep)
    monkeypatch.setattr(ui.pack, "record", record)
    monkeypatch.setattr(corpus, "inspect", inspect)
    cards = [card(tmp_path, name) for name in (PASSING, "Other Bear")]
    report = Report(["cards_1993"])
    assert ui.Ui(tmp_path / "clean").run(cards, report, measure=False) == cards
    assert report.notes["ui"] == {
        "moments": 4,
        "recordings": 2,
        "tests": 8,
        "cpu_seconds": 16.1,
        "stages": {
            "listing": {"cpu_ms": 1000, "elapsed_ms": 500},
            "script": {"cpu_ms": 125, "elapsed_ms": 250},
            "recording": {"cpu_ms": 6000, "elapsed_ms": 3000},
            "inspection": {"cpu_ms": 9000, "elapsed_ms": 6000},
        },
    }


def test_a_fault_no_card_owns_raises_infrastructure_error(
    tmp_path: Path, fakes: Fakes, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(
        ui,
        "swept",
        lambda names, signatures=None, measure=None: ui.Layout(
            corpus.Sweep([], ["client:other/x: broke"], 2), 1
        ),
    )
    report = Report(["cards_1993"])
    with pytest.raises(InfrastructureError) as exc:
        ui.STEP.run([card(tmp_path, PASSING)], report, measure=False)
    assert exc.value.step == "ui"
    assert exc.value.bucket == "layout:unowned"
    assert failures(report) == {}


def test_a_failed_build_raises_infrastructure_error(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(ui, "build", lambda: "error[E0425]: cannot find value")
    report = Report(["cards_1993"])
    with pytest.raises(InfrastructureError) as exc:
        ui.STEP.run([card(tmp_path, PASSING)], report, measure=False)
    assert exc.value.step == "ui"
    assert exc.value.bucket == "ui:build"
    assert failures(report) == {}


def test_incomplete_script_verdict_raises_infrastructure_error(
    tmp_path: Path, fakes: Fakes, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(ui, "ran", lambda checks: {})
    report = Report(["cards_1993"])
    with pytest.raises(InfrastructureError) as exc:
        ui.STEP.run([card(tmp_path, PASSING)], report, measure=False)
    assert exc.value.step == "ui"
    assert exc.value.bucket == "script:incomplete"
    assert failures(report) == {}


def test_incomplete_layout_inspection_raises_infrastructure_error(
    tmp_path: Path, fakes: Fakes, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(
        ui,
        "swept",
        lambda names, signatures=None, measure=None: ui.Layout(
            corpus.Sweep([], [], 0), 2
        ),
    )
    report = Report(["cards_1993"])
    with pytest.raises(InfrastructureError) as exc:
        ui.STEP.run([card(tmp_path, PASSING)], report, measure=False)
    assert exc.value.step == "ui"
    assert exc.value.bucket == "layout:incomplete"
    assert failures(report) == {}


def test_drafts_are_sampled_one_in_eight() -> None:
    names = [f"Bear {i}" for i in range(4000)]
    first = corpus.Part("cards_1993", "a" * 64)
    second = corpus.Part("cards_1993", "b" * 64)
    chosen = {n for n in names if corpus.sampled(first, n)}
    assert 400 < len(chosen) < 600
    # Another digest samples another eighth.
    assert chosen != {n for n in names if corpus.sampled(second, n)}


def test_missing_signatures_of_drafts_are_dropped_but_faults_kept() -> None:
    found = corpus.Sweep(
        ["island/play", "kept-bear/cast"], ["client:kept-bear/cast/yours/1x1: broke"], 3
    )
    assert corpus.without_drafts(found, {"kept-bear"}) == corpus.Sweep(
        ["island/play"], ["client:kept-bear/cast/yours/1x1: broke"], 3
    )


def test_update_names_the_drafts_to_leave_out(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    files = {}
    for name, line in (
        ("Kept Bear", "// Provisional (unread 0123456789ab, proof): x\n"),
        ("Æther Bear", "// Provisional (unread 0123456789ab, ui): x\n"),
        ("Seen", "// Provisional (sampled): x\n"),
        ("Unseen", "// Provisional (proof, ui): x\n"),
        ("Weak", "// Provisional (proof): x\n"),
    ):
        files[name] = tmp_path / f"{name}.rs"
        files[name].write_text(line)
    monkeypatch.setattr(corpus.card_files, "implemented", lambda: files)
    assert corpus.update_arguments(["island/"], tmp_path) == ["island/"]
    arguments = corpus.update_arguments(["--update"], tmp_path)
    assert arguments == ["--update", f"--without={tmp_path / 'drafts.txt'}"]
    assert (tmp_path / "drafts.txt").read_text() == (
        "kept-bear\nseen\nther-bear\nunseen\n"
    )


def test_the_sweep_records_audited_cards_and_sampled_drafts(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    lea = tmp_path / "cards_1993" / "lea"
    lea.mkdir(parents=True)
    files: dict[str, Path] = {}
    for name in ["Audited Bear", *(f"Draft Bear {i}" for i in range(40))]:
        files[name] = lea / f"{name.lower().replace(' ', '_')}.rs"
        files[name].write_text(
            "// Provisional (unread 0123456789ab): x\n"
            if name.startswith("Draft")
            else ""
        )
    monkeypatch.setattr(corpus.card_files, "implemented", lambda: files)
    monkeypatch.setattr(corpus.client_paths, "cache", lambda: tmp_path)
    monkeypatch.setattr(
        corpus, "baseline", lambda *_, **__: tmp_path / "signatures.bin"
    )
    recorded: list[tuple[str, ...]] = []

    def record(_: Path, *selection: str) -> Path:
        recorded.append(selection)
        return tmp_path / "pack"

    monkeypatch.setattr(corpus.pack, "record", record)
    body = {
        "missing": ["draft-bear-1/cast", "audited-bear/cast"],
        "faults": [],
        "tests": 2,
    }
    monkeypatch.setattr(
        corpus,
        "inspect",
        lambda *_: subprocess.CompletedProcess([], 1, json.dumps(body), ""),
    )
    part = corpus.Part("cards_1993", "c" * 64)
    [(_, result)] = list(corpus.sweep([part], tmp_path, tmp_path))
    sampled = sorted(
        n for n in files if n != "Audited Bear" and corpus.sampled(part, n)
    )
    assert sampled
    assert recorded == [("--cards", *sorted(["Audited Bear", *sampled]))]
    assert result.missing == ["audited-bear/cast"]


def test_the_landing_gate_records_only_audited_cards(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    lea = tmp_path / "cards_1993" / "lea"
    lea.mkdir(parents=True)
    files = {
        n: lea / f"{n.lower().replace(' ', '_')}.rs"
        for n in ("Audited Bear", "Draft Bear", "Unseen Bear")
    }
    for name, path in files.items():
        words = {"Unseen Bear": "ui", "Draft Bear": "unread 0123456789ab, proof"}
        path.write_text(f"// Provisional ({words.get(name, 'proof')}): x\n")
    monkeypatch.setattr(corpus.card_files, "implemented", lambda **_: files)
    monkeypatch.setattr(
        corpus, "baseline", lambda *_, **__: tmp_path / "signatures.bin"
    )
    recorded: list[tuple[str, ...]] = []
    selected: Path = tmp_path / "pack"
    selected.touch()

    def record(_: Path, *selection: str) -> Path:
        recorded.append(selection)
        return selected

    monkeypatch.setattr(corpus.pack, "record", record)
    body = {"missing": [], "faults": [], "tests": 0}
    monkeypatch.setattr(
        corpus,
        "inspect",
        lambda *_: subprocess.CompletedProcess([], 0, json.dumps(body), ""),
    )
    list(corpus.coverage(["cards_1993"], tmp_path, tmp_path))
    assert recorded == [("--cards", "Audited Bear")]


def test_a_crashing_sweep_rejects_only_the_card_whose_own_sweep_crashes(
    tmp_path: Path, fakes: Fakes, monkeypatch: pytest.MonkeyPatch
) -> None:
    """When recording one card's pack crashes, the step sweeps halves until that card is
    alone. The others keep their own sweep's faults, and the notes add up every sweep.
    """
    crashing: str = "Crashing Bear"

    def swept(
        names: list[str], signatures: Path | None = None, measure: object = None
    ) -> ui.Layout:
        if crashing in names:
            raise subprocess.CalledProcessError(101, ["vellum_record"], "", "panicked")
        return fakes.swept(names, signatures)

    monkeypatch.setattr(ui, "swept", swept)
    names = [PASSING, CRAMPED, crashing, "Other Bear", "Fourth Bear"]
    report = Report(["cards_1993"])
    passed = ui.STEP.run([card(tmp_path, n) for n in names], report, measure=False)
    assert [c.name for c in passed] == [PASSING, "Other Bear", "Fourth Bear"]
    assert failures(report) == {
        CRAMPED: ["layout:overlap"],
        crashing: ["layout:crashed"],
    }
    assert sorted(n for r in fakes.recorded for n in r) == sorted(
        n for n in names if n != crashing
    )
    assert report.notes["ui"]["recordings"] == 8  # type: ignore[index]
    assert report.notes["ui"]["tests"] == 16  # type: ignore[index]


def test_a_sweep_failing_for_every_card_is_one_setup_failure(
    tmp_path: Path, fakes: Fakes, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A sweep that fails whatever cards it records, as when `data/client/corpus.txt` names a
    recording the recorder no longer makes, is a setup failure of the run. It is found after
    two sweeps, the whole pack and the first card alone, and is not split down to every card.
    """
    stale: str = (
        'corpus.txt names 9 unknown recordings, first "keldon-marauders/generated-57"'
    )
    sweeps: list[list[str]] = []

    def swept(
        names: list[str], signatures: Path | None = None, measure: object = None
    ) -> ui.Layout:
        sweeps.append(names)
        raise ValueError(stale)

    monkeypatch.setattr(ui, "swept", swept)
    names = [PASSING, CRAMPED, "Other Bear", "Fourth Bear"]
    report = Report(["cards_1993"])
    with pytest.raises(InfrastructureError) as exc:
        ui.STEP.run([card(tmp_path, n) for n in names], report, measure=False)
    assert exc.value.step == "ui"
    assert exc.value.bucket == "ui:setup"
    assert exc.value.detail == stale
    assert failures(report) == {}
    assert len(sweeps) == 2
    assert report.notes["ui_setup"] == stale


def test_a_crashing_recorder_is_a_setup_failure_whatever_its_arguments(
    tmp_path: Path, fakes: Fakes, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The recorder's command line lists the cards, so its exit is compared without it."""

    def swept(
        names: list[str], signatures: Path | None = None, measure: object = None
    ) -> ui.Layout:
        raise subprocess.CalledProcessError(101, ["/x/record", "--cards", *names])

    monkeypatch.setattr(ui, "swept", swept)
    names = [PASSING, "Other Bear"]
    report = Report(["cards_1993"])
    with pytest.raises(InfrastructureError) as exc:
        ui.STEP.run([card(tmp_path, n) for n in names], report, measure=False)
    assert exc.value.step == "ui"
    assert exc.value.bucket == "ui:setup"
    assert exc.value.detail == "record exited 101"
    assert failures(report) == {}
    assert report.notes["ui_setup"] == "record exited 101"


def test_baseline_builds_clean_client_and_reports_failures(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    snapshot = tmp_path / "signatures.bin"
    built: list[str] = []
    monkeypatch.setattr(
        ui.client_cli, "scoped_build", lambda name: built.append(name) or 0
    )
    monkeypatch.setattr(ui.client_cli, "program", lambda name: tmp_path / name)
    monkeypatch.setattr(corpus, "baseline", lambda *_, **kwargs: snapshot)
    with ExitStack() as resources:
        assert ui.baseline(resources) == snapshot
    assert built == ["client"]

    monkeypatch.setattr(ui.client_cli, "scoped_build", lambda _name: 1)
    with ExitStack() as resources:
        assert (
            ui.baseline(resources)
            == "the client's recorder and inspector did not build"
        )

    monkeypatch.setattr(ui.client_cli, "scoped_build", lambda _name: 0)

    def broken_baseline(
        inspector: Path,
        recorder: Path,
        temp: Path,
        *,
        keep_local: bool,
        **kwargs: object,
    ) -> Path:
        raise ValueError('corpus.txt names 1 unknown recording, first "x/y"')

    monkeypatch.setattr(corpus, "baseline", broken_baseline)
    with ExitStack() as resources:
        assert (
            ui.baseline(resources)
            == 'corpus.txt names 1 unknown recording, first "x/y"'
        )


def test_build_compiles_engine_cli_and_client_replay_tools(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    commands: list[list[str]] = []
    built: list[str] = []

    def fake_command(args: list[str]) -> subprocess.CompletedProcess[str]:
        commands.append(args)
        return subprocess.CompletedProcess[str](args, 0, "", "")

    monkeypatch.setattr(ui.card_check, "command", fake_command)
    monkeypatch.setattr(
        ui.client_cli, "scoped_build", lambda name: built.append(name) or 0
    )
    assert ui.build() == ""
    assert commands == [ui.BUILD_CLI]
    assert built == ["client"]

    monkeypatch.setattr(ui.client_cli, "scoped_build", lambda _name: 1)
    assert ui.build() == "the client's recorder and inspector did not build"

    built.clear()
    monkeypatch.setattr(
        ui.card_check,
        "command",
        lambda args: subprocess.CompletedProcess[str](
            args, 1, "", "error[E0425]: cannot find value\n"
        ),
    )
    assert ui.build() == "error[E0425]: cannot find value"
    assert built == []


def test_ui_builds_request_only_inspector_and_recorder_without_tests_or_examples(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    cargo_calls: list[list[str]] = []
    monkeypatch.setattr(
        ui.card_check,
        "command",
        lambda args: subprocess.CompletedProcess[str](args, 0, "", ""),
    )
    monkeypatch.setattr(
        ui.client_cli.cargo,
        "run",
        lambda args, _env: cargo_calls.append(args) or 0,
    )
    monkeypatch.setattr(ui.client_cli, "program", lambda name: tmp_path / name)
    snapshot = tmp_path / "signatures.bin"
    monkeypatch.setattr(corpus, "baseline", lambda *_, **kwargs: snapshot)

    with ExitStack() as resources:
        assert ui.baseline(resources) == snapshot
    assert ui.build() == ""
    assert len(cargo_calls) == 2
    for args in cargo_calls:
        assert "--tests" not in args
        assert "--examples" not in args
        assert "--bins" not in args
        assert "--profile" in args
        assert args[args.index("--profile") + 1] == "test"
        bins = {args[i + 1] for i, arg in enumerate(args) if arg == "--bin"}
        assert bins == {"client", "record"}
        features = set(args[args.index("--features") + 1].split(","))
        assert features == {
            "game_play/driver",
            "vellum_host/drive",
            "tools",
            "windows-sys/Win32_Graphics_Gdi",
        }


def test_swept_reuses_provided_baseline_and_reports_card_faults(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    baseline_path = tmp_path / "clean-baseline.bin"
    pack_path: Path = tmp_path / "cards.bin"
    # Only the inspector needs access to the pack. The step can use its count.
    inspected: list[tuple[str, ...]] = []
    seen_signatures: list[Path | None] = []

    monkeypatch.setattr(ui.client_cli, "program", lambda name: tmp_path / name)
    monkeypatch.setattr(
        corpus,
        "baseline",
        lambda *_: (_ for _ in ()).throw(AssertionError("should not rebuild baseline")),
    )
    monkeypatch.setattr(ui.pack, "record", lambda recorder, *args: pack_path)

    def fake_inspect(
        inspector: Path, selected: Path, *args: str
    ) -> subprocess.CompletedProcess[str]:
        assert selected == pack_path
        inspected.append(args)
        body = {"missing": [], "faults": [], "tests": 4, "recordings": 1}
        return subprocess.CompletedProcess([], 0, json.dumps(body), "")

    monkeypatch.setattr(corpus, "inspect", fake_inspect)
    layout = ui.swept([PASSING], baseline_path)
    assert layout.recordings == 1
    assert layout.sweep.tests == 4
    assert inspected == [("--against", str(baseline_path), "--windows", ui.WINDOWS)]

    fake: Fakes = Fakes()

    def recording_swept(
        names: list[str], signatures: Path | None = None, measure: object = None
    ) -> ui.Layout:
        seen_signatures.append(signatures)
        return fake.swept(names, signatures)

    monkeypatch.setattr(ui, "build", lambda: "")
    monkeypatch.setattr(ui, "listed", fake.listed)
    monkeypatch.setattr(ui, "ran", fake.ran)
    monkeypatch.setattr(ui, "swept", recording_swept)
    report = Report(["cards_1993"])
    passed = ui.Ui(baseline=baseline_path).run(
        [card(tmp_path, PASSING), card(tmp_path, CRAMPED)], report, measure=False
    )
    assert [c.name for c in passed] == [PASSING]
    assert seen_signatures == [baseline_path]
    assert failures(report) == {CRAMPED: ["layout:overlap"]}


@pytest.mark.parametrize(
    "event", ["cache-hit", "evicted-during-copy", "layout-failure"]
)
def test_ingest_keeps_clean_signatures_through_layout_pruning(
    args: argparse.Namespace,
    sources: card_tools.Sources,
    tmp_path: Path,
    own_cache: Path,
    monkeypatch: pytest.MonkeyPatch,
    event: str,
) -> None:
    Path(args.manifest).write_text(json.dumps([PASSING]))
    clean: bytes = b"clean corpus signatures"
    shared: Path = corpus.client_paths.cache() / "corpus-signatures-fixture.bin"
    shared.write_bytes(clean)
    clean_pack: Path = shared.with_name("recordings-clean-fixture.bin")
    draft_pack: Path = own_cache / "draft.pack"
    draft_pack.write_bytes(encode([("kept-bear/cast", 0, "[]")]))
    clean_recordings: list[Path] = []
    rebuilt: list[Path] = []
    inspected: list[Path] = []
    monkeypatch.delenv("VELLUM_CLIENT_DATA", raising=False)
    monkeypatch.setattr(ui.client_cli, "scoped_build", lambda _: 0)
    monkeypatch.setattr(ui.client_cli, "program", lambda name: tmp_path / name)
    monkeypatch.setattr(corpus, "_snapshot_cache_path", lambda *_: shared)
    monkeypatch.setattr(ui, "baseline", ui_baseline)
    monkeypatch.setattr(ui, "swept", ui_sweep)

    if event == "evicted-during-copy":
        copy: Callable[[Path, Path], Path] = shutil.copyfile

        def evict_before_copy(source: Path, destination: Path) -> Path:
            if source == shared:
                assert shared.is_file()
                cache_prune.prune(own_cache, limit=0)
                assert not clean_pack.exists()
            return copy(source, destination)

        monkeypatch.setattr(shutil, "copyfile", evict_before_copy)

    def record(_: Path, *selection: str) -> Path:
        if not selection:
            assert lea(sources) == ["written_bear.rs"]
            clean_recordings.append(clean_pack)
            clean_pack.write_bytes(encode([("written-bear/cast", 0, "[]")]))
            return clean_pack
        assert selection == ("--cards", PASSING)
        assert "kept_bear.rs" in lea(sources)
        assert shared.is_file()
        cache_prune.prune(own_cache, limit=0)
        assert not shared.exists()
        return draft_pack

    def inspect(
        _: Path, selected: Path, operation: str, filename: str, *windows: str
    ) -> subprocess.CompletedProcess[str]:
        snapshot = Path(filename)
        if operation == "--snapshot":
            assert selected == clean_pack
            assert clean_pack.is_file()
            assert lea(sources) == ["written_bear.rs"]
            rebuilt.append(snapshot)
            snapshot.write_bytes(clean)
            return subprocess.CompletedProcess[str]([], 0, "", "")
        assert (selected, operation, windows) == (
            draft_pack,
            "--against",
            ("--windows", ui.WINDOWS),
        )
        assert snapshot != shared
        assert snapshot.read_bytes() == clean
        inspected.append(snapshot)
        if event == "layout-failure":
            return subprocess.CompletedProcess[str]([], 2, "", "inspector failed")
        body = {"missing": [], "faults": [], "tests": 1}
        return subprocess.CompletedProcess[str]([], 0, json.dumps(body), "")

    monkeypatch.setattr(ui.pack, "record", record)
    monkeypatch.setattr(corpus, "inspect", inspect)
    report = run(args, sources, expected=1 if event == "layout-failure" else 0)
    seconds = json.loads(report.read_text())["notes"]["baseline"]["seconds"]
    assert {"record", "corpus_lock_wait", "corpus_copy"} <= seconds.keys()
    assert ("signatures" in seconds) == (event == "evicted-during-copy")

    (snapshot,) = inspected
    if event == "evicted-during-copy":
        assert clean_recordings == [clean_pack, clean_pack]
        assert rebuilt == [snapshot]
    else:
        assert clean_recordings == [clean_pack]
        assert not rebuilt
    assert not snapshot.parent.exists()
    assert (cache() / "oracles.json").is_file()
    saved_ui = cache() / "ui.json"
    if event == "layout-failure":
        assert not saved_ui.exists()
    else:
        inputs = json.loads(saved_ui.read_text())["data"]["inputs"]
        assert inputs["external"] == checkpoint_inputs.digest(
            [hashlib.sha256(clean).hexdigest(), None]
        )


def _init_clean_repo(root: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    root.mkdir(parents=True, exist_ok=True)
    (root / "README.md").write_text("clean\n")
    subprocess.run(["git", "init", "-q", str(root)], check=True)
    commit(root)
    monkeypatch.setattr(paths, "REPO", root)
    monkeypatch.setattr(checkpoint_inputs, "toolchain", lambda: ["rustc 1.0"])
    monkeypatch.delenv("VELLUM_CLIENT_DATA", raising=False)


def test_baseline_reuses_clean_snapshot_across_concurrent_attempts(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    isolated_git: None,
) -> None:
    repo = tmp_path / "repo"
    _init_clean_repo(repo, monkeypatch)
    other = tmp_path / "second"
    subprocess.run(
        [
            "git",
            "-C",
            str(repo),
            "worktree",
            "add",
            "-q",
            "--detach",
            str(other),
            "HEAD",
        ],
        check=True,
    )
    base_path = os.environ.get("PATH", "")
    monkeypatch.setenv("PATH", f"{repo / 'tools'}{os.pathsep}{base_path}")
    clean_bytes: bytes = b"clean-corpus-signatures-v1"
    builds: int = 0
    snapshots: int = 0
    started: threading.Event = threading.Event()
    waiting: threading.Event = threading.Event()
    lock: threading.Lock = threading.Lock()
    file_lock: Callable[..., AbstractContextManager[None, bool | None]] = (
        system.file_lock
    )

    @contextmanager
    def observe_lock(path: Path) -> Iterator[None]:
        if started.is_set():
            # Prove the second checkout found the first worker's busy entry.
            with pytest.raises(system.LockHeld), file_lock(path, timeout=0):
                pytest.fail("expected a shared entry lock")
            waiting.set()
        with file_lock(path):
            yield

    monkeypatch.setattr(system, "file_lock", observe_lock)

    def fake_build(_name: str) -> int:
        nonlocal builds
        with lock:
            builds += 1
        started.set()
        assert waiting.wait(timeout=30)
        return 0

    def fake_corpus_baseline(
        _inspector: Path,
        _recorder: Path,
        temp: Path,
        *,
        keep_local: bool,
        **kwargs: object,
    ) -> Path:
        nonlocal snapshots
        assert keep_local is True
        with lock:
            snapshots += 1
        out = temp / "signatures.bin"
        out.write_bytes(clean_bytes)
        return out

    monkeypatch.setattr(ui.client_cli, "scoped_build", fake_build)
    monkeypatch.setattr(ui.client_cli, "program", lambda name: tmp_path / name)
    monkeypatch.setattr(corpus, "baseline", fake_corpus_baseline)

    results: list[Path | str] = ["", ""]
    stats: list[baseline_cache.Diagnostics] = [
        baseline_cache.Diagnostics(),
        baseline_cache.Diagnostics(),
    ]
    errors: list[BaseException] = []
    stacks: list[ExitStack[None]] = [ExitStack(), ExitStack()]

    def worker(index: int) -> None:
        try:
            results[index] = ui.baseline(stacks[index], stats[index])
        except BaseException as exc:  # pragma: no cover - surfaced by assertion below
            errors.append(exc)

    try:
        first = threading.Thread(target=worker, args=(0,))
        second = threading.Thread(target=worker, args=(1,))
        first.start()
        assert started.wait(timeout=30)
        # The producer has finished reading its inputs and is inside fake_build.
        monkeypatch.setattr(paths, "REPO", other)
        monkeypatch.setenv("PATH", f"{other / 'tools'}{os.pathsep}{base_path}")
        second.start()
        first.join(timeout=30)
        second.join(timeout=30)
        assert not errors
        assert [d.cache for d in stats] == ["miss", "hit"]
        assert set(stats[1].seconds) == {"identity", "lock_wait", "copy"}
        first_path, second_path = results
        assert isinstance(first_path, Path) and isinstance(second_path, Path)
        assert builds == 1
        assert snapshots == 1
        assert first_path != second_path
        assert first_path.read_bytes() == clean_bytes
        assert second_path.read_bytes() == clean_bytes

        # Closing one attempt's ExitStack removes only its own private copy.
        stacks[0].close()
        assert not first_path.exists()
        assert second_path.is_file()
        assert second_path.read_bytes() == clean_bytes
    finally:
        for stack in stacks:
            stack.close()


def test_baseline_cache_normalizes_worktree_path_and_ignores_scheduling_env(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    isolated_git: None,
) -> None:
    repo_a = tmp_path / "tree-01"
    _init_clean_repo(repo_a, monkeypatch)
    repo_b = tmp_path / "tree-02"
    subprocess.run(
        [
            "git",
            "-C",
            str(repo_a),
            "worktree",
            "add",
            "-q",
            "--detach",
            str(repo_b),
            "HEAD",
        ],
        check=True,
    )
    venv_a = repo_a / "tools" / ".venv" / "bin"
    venv_b = repo_b / "tools" / ".venv" / "bin"
    venv_a.mkdir(parents=True)
    venv_b.mkdir(parents=True)
    base_path = os.environ.get("PATH", "")

    monkeypatch.setenv("PATH", f"{venv_a}{os.pathsep}{base_path}")
    monkeypatch.setenv("CARGO_TARGET_DIR", str(repo_a / "target"))
    monkeypatch.setenv("CARGO_BUILD_BUILD_DIR", str(repo_a / "target"))
    monkeypatch.setenv("CARGO_BUILD_JOBS", "2")
    monkeypatch.setenv("CARGO_TERM_QUIET", "true")
    monkeypatch.setenv("RUST_TEST_THREADS", "2")
    monkeypatch.setenv("VELLUM_FUZZ_JOBS", "1")
    monkeypatch.delenv("CARGO_HOME", raising=False)
    id_a = baseline_cache.clean_identity()
    assert id_a is not None

    cargo_alias = tmp_path / "cloud-cargo-home"
    default_cargo = Path.home() / ".cargo"
    if default_cargo.exists():
        cargo_alias.symlink_to(default_cargo)
        monkeypatch.setenv("CARGO_HOME", str(cargo_alias))

    monkeypatch.setattr(paths, "REPO", repo_b)
    monkeypatch.setenv("PATH", f"{venv_b}{os.pathsep}{base_path}")
    monkeypatch.setenv("CARGO_TARGET_DIR", str(repo_b / "target"))
    monkeypatch.setenv("CARGO_BUILD_BUILD_DIR", str(repo_b / "target"))
    monkeypatch.setenv("CARGO_BUILD_JOBS", "8")
    monkeypatch.setenv("CARGO_TERM_QUIET", "false")
    monkeypatch.setenv("RUST_TEST_THREADS", "8")
    monkeypatch.setenv("VELLUM_FUZZ_JOBS", "4")
    id_b = baseline_cache.clean_identity()
    assert id_b == id_a

    # External target dirs and distinct Cargo homes still invalidate reuse.
    monkeypatch.setenv("CARGO_TARGET_DIR", str(tmp_path / "external-target"))
    assert baseline_cache.clean_identity() != id_a
    monkeypatch.setenv("CARGO_TARGET_DIR", str(repo_b / "target"))
    custom_cargo = tmp_path / "custom-cargo"
    custom_cargo.mkdir()
    monkeypatch.setenv("CARGO_HOME", str(custom_cargo))
    assert baseline_cache.clean_identity() != id_a


def test_baseline_cache_rejects_failed_producer_changed_inputs_corruption_and_pruning(
    tmp_path: Path,
    own_cache: Path,
    monkeypatch: pytest.MonkeyPatch,
    isolated_git: None,
) -> None:
    repo = tmp_path / "repo"
    _init_clean_repo(repo, monkeypatch)
    payload: bytes = b"clean-v1"
    builds: int = 0
    fail_build: bool = True

    def fake_build(_name: str) -> int:
        nonlocal builds
        builds += 1
        return 1 if fail_build else 0

    def fake_corpus_baseline(
        _inspector: Path,
        _recorder: Path,
        temp: Path,
        *,
        keep_local: bool,
        **kwargs: object,
    ) -> Path:
        assert keep_local is True
        out = temp / "signatures.bin"
        out.write_bytes(payload)
        return out

    monkeypatch.setattr(ui.client_cli, "scoped_build", fake_build)
    monkeypatch.setattr(ui.client_cli, "program", lambda name: tmp_path / name)
    monkeypatch.setattr(corpus, "baseline", fake_corpus_baseline)

    # 1. A failed producer never publishes a cache entry.
    with ExitStack() as resources:
        assert (
            ui.baseline(resources)
            == "the client's recorder and inspector did not build"
        )
    assert builds == 1
    assert not list((own_cache / "phase" / "baselines").glob("entry-*.json"))

    # 2. First succeeding attempt populates the cache; second hits it.
    fail_build = False
    with ExitStack() as resources:
        first = ui.baseline(resources)
        assert isinstance(first, Path) and first.read_bytes() == payload
    assert builds == 2
    with ExitStack() as resources:
        second = ui.baseline(resources)
        assert isinstance(second, Path) and second.read_bytes() == payload
    assert builds == 2

    # 3. Dirty checkout bypasses cache completely.
    dirty = repo / "untracked.txt"
    dirty.write_text("dirty")
    payload = b"dirty-v1"
    with ExitStack() as resources:
        stats = baseline_cache.Diagnostics()
        got = ui.baseline(resources, stats)
        assert stats.cache == "bypass_inputs"
        assert set(stats.seconds) == {"identity", "compile"}
        assert isinstance(got, Path) and got.read_bytes() == b"dirty-v1"
    assert builds == 3
    dirty.unlink()
    payload = b"clean-v1"
    with ExitStack() as resources:
        got = ui.baseline(resources)
        assert isinstance(got, Path) and got.read_bytes() == b"clean-v1"
    assert builds == 3

    # 4. External data, toolchain, build settings, and applicable env invalidate reuse.
    ext = tmp_path / "client-data"
    ext.mkdir()
    (ext / "badges.json").write_text('{"a": 1}')
    monkeypatch.setenv("VELLUM_CLIENT_DATA", str(ext))
    payload = b"ext-v1"
    with ExitStack() as resources:
        got = ui.baseline(resources)
        assert isinstance(got, Path) and got.read_bytes() == b"ext-v1"
    assert builds == 4
    (ext / "badges.json").write_text('{"a": 2}')
    payload = b"ext-v2"
    with ExitStack() as resources:
        got = ui.baseline(resources)
        assert isinstance(got, Path) and got.read_bytes() == b"ext-v2"
    assert builds == 5
    monkeypatch.delenv("VELLUM_CLIENT_DATA")

    monkeypatch.setattr(checkpoint_inputs, "toolchain", lambda: ["rustc 2.0"])
    payload = b"tc-v2"
    with ExitStack() as resources:
        got = ui.baseline(resources)
        assert isinstance(got, Path) and got.read_bytes() == b"tc-v2"
    assert builds == 6

    orig_args = ui.client_cli.scoped_build_args
    monkeypatch.setattr(
        ui.client_cli, "scoped_build_args", lambda name: [*orig_args(name), "--locked"]
    )
    payload = b"args-v2"
    with ExitStack() as resources:
        got = ui.baseline(resources)
        assert isinstance(got, Path) and got.read_bytes() == b"args-v2"
    assert builds == 7
    monkeypatch.setattr(ui.client_cli, "scoped_build_args", orig_args)

    monkeypatch.setenv("RUSTFLAGS", "-C debuginfo=0")
    payload = b"env-v2"
    with ExitStack() as resources:
        got = ui.baseline(resources)
        assert isinstance(got, Path) and got.read_bytes() == b"env-v2"
    assert builds == 8
    monkeypatch.delenv("RUSTFLAGS")

    # 5. Corruption in payload or metadata cannot supply a stale or corrupt snapshot.
    identity = baseline_cache.clean_identity()
    assert identity is not None
    base_dir = own_cache / "phase" / "baselines"
    bin_path = base_dir / f"entry-{identity.key}.bin"
    meta_path = base_dir / f"entry-{identity.key}.json"
    bin_path.write_bytes(b"corrupted-bytes")
    fail_build = True
    with ExitStack() as resources:
        stats = baseline_cache.Diagnostics()
        assert isinstance(ui.baseline(resources, stats), str)
        assert stats.cache == "invalid"
        assert not bin_path.exists() and not meta_path.exists()
    assert builds == 9
    fail_build = False
    payload = b"rebuilt-after-bin-corrupt"
    with ExitStack() as resources:
        got = ui.baseline(resources)
        assert isinstance(got, Path) and got.read_bytes() == payload
    assert builds == 10

    meta_path.write_text("{not valid json")
    payload = b"rebuilt-after-meta-corrupt"
    with ExitStack() as resources:
        got = ui.baseline(resources)
        assert isinstance(got, Path) and got.read_bytes() == payload
    assert builds == 11

    # 6. Size-ceiling pruning retains the newest verified snapshot across waves, while
    # stale age eviction and disk-pressure recovery still evict it and preserve active
    # private copies.
    with ExitStack() as resources:
        private = ui.baseline(resources)
        assert isinstance(private, Path) and private.read_bytes() == payload
        assert builds == 11
        cache_prune.prune(own_cache, limit=0)
        assert bin_path.exists() and meta_path.exists()
        assert private.is_file() and private.read_bytes() == payload

    with ExitStack() as resources:
        reused = ui.baseline(resources)
        assert isinstance(reused, Path) and reused.read_bytes() == payload
        assert builds == 11
        cache_prune.recover_free_space(own_cache, minimum=10**18)
        assert not bin_path.exists()
        assert not meta_path.exists()
        assert reused.is_file() and reused.read_bytes() == payload

    payload = b"rebuilt-after-prune"
    with ExitStack() as resources:
        got = ui.baseline(resources)
        assert isinstance(got, Path) and got.read_bytes() == payload
    assert builds == 12

    # 7. Cache stays bounded to MAX_ENTRIES.
    for i in range(baseline_cache.MAX_ENTRIES + 3):
        monkeypatch.setenv("VELLUM_COMMIT", f"{i:040x}")
        payload = f"bounded-{i}".encode()
        with ExitStack() as resources:
            got = ui.baseline(resources)
            assert isinstance(got, Path) and got.read_bytes() == payload
    kept_metas = list(base_dir.glob("entry-*.json"))
    kept_bins = list(base_dir.glob("entry-*.bin"))
    assert len(kept_metas) <= baseline_cache.MAX_ENTRIES
    assert len(kept_bins) <= baseline_cache.MAX_ENTRIES


def test_cli_built_skips_redundant_cli_build_when_binary_is_present(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = Fakes()
    cli_builds = 0
    client_builds = 0

    def count_cli() -> str:
        nonlocal cli_builds
        cli_builds += 1
        return ""

    def count_client() -> str:
        nonlocal client_builds
        client_builds += 1
        return ""

    monkeypatch.setattr(ui, "build_cli", count_cli)
    monkeypatch.setattr(ui, "build_client", count_client)
    monkeypatch.setattr(ui, "listed", fake.listed)
    monkeypatch.setattr(ui, "ran", fake.ran)
    monkeypatch.setattr(ui, "swept", fake.swept)

    present = False
    monkeypatch.setattr(ui, "_cli_present", lambda: present)
    one = card(tmp_path, PASSING)

    # Missing binary still triggers `build_cli`.
    ui.Ui(cli_built=True).run([one], Report(["cards_1993"]), measure=False)
    assert (cli_builds, client_builds) == (1, 1)

    # Present binary skips `build_cli` and only builds the client.
    present = True
    ui.Ui(cli_built=True).run([one], Report(["cards_1993"]), measure=False)
    assert (cli_builds, client_builds) == (1, 2)

    # Default `cli_built=False` still builds both.
    ui.Ui().run([one], Report(["cards_1993"]), measure=False)
    assert (cli_builds, client_builds) == (2, 3)


def test_listed_calls_script_moments_without_scanning_all_card_files(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    def fail_scan(_root: Path) -> dict[str, str]:
        raise AssertionError("card_files should not be called by ui.listed")

    called: list[list[str]] = []

    def fake_moments(_root: Path, cards: list[str]) -> dict[str, str]:
        called.append(list(cards))
        return {"kept-bear/cast/yours": "abc", "kept-bear/cast/theirs": "def"}

    monkeypatch.setattr(ui.script, "card_files", fail_scan)
    monkeypatch.setattr(ui.script, "moments", fake_moments)

    assert ui.listed([]) == []
    assert called == []
    assert ui.listed(["kept-bear"]) == [
        "script:kept-bear/cast/yours",
        "script:kept-bear/cast/theirs",
    ]
    assert called == [["kept-bear"]]


def test_baseline_cache_records_safe_reason_codes_without_env_values(
    tmp_path: Path,
    own_cache: Path,
    monkeypatch: pytest.MonkeyPatch,
    isolated_git: None,
) -> None:
    repo = tmp_path / "repo"
    _init_clean_repo(repo, monkeypatch)
    monkeypatch.setattr(ui.client_cli, "scoped_build", lambda _: 0)
    monkeypatch.setattr(ui.client_cli, "program", lambda name: tmp_path / name)

    def fake_corpus_baseline(
        _inspector: Path,
        _recorder: Path,
        temp: Path,
        *,
        keep_local: bool,
        **kwargs: object,
    ) -> Path:
        out = temp / "signatures.bin"
        out.write_bytes(b"baseline-bytes")
        return out

    monkeypatch.setattr(corpus, "baseline", fake_corpus_baseline)

    # First run on an empty cache records miss + absent.
    stats = baseline_cache.Diagnostics()
    with ExitStack() as resources:
        assert isinstance(ui.baseline(resources, stats), Path)
    assert stats.packet()["cache"] == {"miss": 1}
    assert stats.packet()["reason"] == {"absent": 1}

    # Matching run hits with no failure reason.
    stats = baseline_cache.Diagnostics()
    with ExitStack() as resources:
        assert isinstance(ui.baseline(resources, stats), Path)
    assert stats.packet()["cache"] == {"hit": 1}
    assert "reason" not in stats.packet()

    # Different env on the same commit/tree records input_mismatch without leaking the value.
    secret = "secret-flag-value-never-logged"
    monkeypatch.setenv("RUSTFLAGS", secret)
    stats = baseline_cache.Diagnostics()
    with ExitStack() as resources:
        assert isinstance(ui.baseline(resources, stats), Path)
    packet_text = json.dumps(stats.packet())
    assert stats.packet()["cache"] == {"miss": 1}
    assert stats.packet()["reason"] == {"input_mismatch": 1}
    assert secret not in packet_text
    monkeypatch.delenv("RUSTFLAGS")

    # Missing metadata (orphaned payload) records invalid + missing_meta.
    identity = baseline_cache.clean_identity()
    assert identity is not None
    base_dir = own_cache / "phase" / "baselines"
    meta_path = base_dir / f"entry-{identity.key}.json"
    bin_path = base_dir / f"entry-{identity.key}.bin"
    meta_path.unlink()
    stats = baseline_cache.Diagnostics()
    with ExitStack() as resources:
        assert isinstance(ui.baseline(resources, stats), Path)
    assert stats.packet()["cache"] == {"invalid": 1}
    assert stats.packet()["reason"] == {"missing_meta": 1}

    # Corrupted payload records invalid + checksum_mismatch.
    bin_path.write_bytes(b"corrupt")
    stats = baseline_cache.Diagnostics()
    with ExitStack() as resources:
        assert isinstance(ui.baseline(resources, stats), Path)
    assert stats.packet()["cache"] == {"invalid": 1}
    assert stats.packet()["reason"] == {"checksum_mismatch": 1}

    # Unsafe git env records bypass_inputs + unsafe_git_env without leaking the value.
    monkeypatch.setenv("GIT_DIR", str(tmp_path / "secret-git-dir"))
    stats = baseline_cache.Diagnostics()
    with ExitStack() as resources:
        assert isinstance(ui.baseline(resources, stats), Path)
    assert stats.packet()["cache"] == {"bypass_inputs": 1}
    assert stats.packet()["reason"] == {"unsafe_git_env": 1}
    assert "secret-git-dir" not in json.dumps(stats.packet())
