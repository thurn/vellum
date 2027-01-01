"""The counts, fuzz, exhaust, scale, ignite and ignite-lint check families: their manifest and their adapter."""

from __future__ import annotations

import json
import re
import subprocess
import sys
import tomllib
from collections.abc import Callable, Iterator, Sequence
from pathlib import Path
from unittest.mock import patch

import pytest

from vellum_tools import calibration, count_gate, count_trend, paths
from vellum_tools.ignite import rest as adapter

CHECKS: Path = paths.REPO / "ignite" / "checks"
FORBIDDEN: list[str] = [
    name
    for name in (
        "tokens lanes step_runner selection rust_fit python_fit runlog runstore verdicts budget "
        "hang flaky bisect slow_ci sweep nightly warm caches incidents deadline clock "
        "check_value checks"
    ).split()
]


def test_the_adapter_imports_no_orchestration_module() -> None:
    source = Path(adapter.__file__).read_text()
    for name in FORBIDDEN:
        assert not re.search(rf"^\s*from \.+ import .*\b{name}\b", source, re.M), name
        assert f"vellum_tools.{name}" not in source


def test_count_trend_imports_no_ticket_orchestration() -> None:
    source = Path(count_trend.__file__).read_text()
    assert "from . import paths\n" in source
    # `verdicts` is imported only inside the function that serves today's CI.
    assert not re.search(r"^from \. import .*verdicts", source, re.M)


def matches(pattern: str, path: str) -> bool:
    """Whether a path input of a manifest covers `path`: a glob, a file or a directory."""
    if pattern.startswith("crate:") or pattern == "crate-closure":
        return False
    if pattern.endswith("/**"):
        return path.startswith(pattern[:-2])
    return path == pattern or path.startswith(pattern.rstrip("/") + "/")


def test_a_change_under_ignite_selects_only_ignites_families() -> None:
    declared = [tomllib.loads(file.read_text()) for file in CHECKS.glob("*.toml")]
    products = {n: p for d in declared for n, p in d.get("product", {}).items()}
    selected: set[str] = set()
    for name, family in (
        (n, f) for d in declared for n, f in d.get("family", {}).items()
    ):
        # `crate-closure` names the crates of the workspace that the family's products build in.
        dirs = {
            products[p].get("dir") for p in family.get("needs", []) if p in products
        }
        if any(
            matches(str(i), "ignite/crates/ignite_core/src/lib.rs")
            or (i == "crate-closure" and "ignite" in dirs)
            for i in family["inputs"]
        ):
            selected.add(name)
    expected = {"ignite", "ignite-integration", "ignite-platform", "ignite-lint"}
    if any("ignite-clippy" in d.get("family", {}) for d in declared):
        expected.add("ignite-clippy")
    assert selected == expected


def test_ignite_tip_lists_exactly_the_tests_left_out_of_the_release() -> None:
    families = tomllib.loads((CHECKS / "rest.toml").read_text())["family"]
    release = families["ignite"]
    tip = families["ignite-integration"]
    assert release["stage"] == "gate"
    assert tip["stage"] == "candidate"
    for key in ("platforms", "defer_platforms", "scope_dependents"):
        assert tip[key] == release[key]
    selector = "tools/src/vellum_tools/ignite/gate_targets.py"
    assert selector in release["inputs"]
    assert set(release["inputs"]) == set(tip["inputs"])
    selection = tip["list"].split(" -E ")[1]
    assert "binary_id(=ignite_cli::integration)" in selection
    assert "binary_id(=ignite_daemon)" in selection
    assert release["list"].split(" -E ")[1] == f"!({selection})"
    assert set(tip["listing_excludes"]) == {
        "ignite_core",
        "ignite_git",
        "ignite_hub",
        "ignite_os",
        "ignite_sim",
        "ignite_store",
    }

    # Even when the selector falls back to Cargo's default test targets,
    # express leaves the CLI integration tests to tip verification.
    nextest = tomllib.loads((CHECKS.parent / ".config/nextest.toml").read_text())
    express = nextest["profile"]["express"]["default-filter"]
    assert express.lstrip().startswith("not (")
    assert "binary_id(=ignite_cli::integration)" in express


def card(name: str) -> str:
    return (
        "// Generated from the card store by `just card header`.\n"
        f"//! {name}\n//! Creature\n"
        "// End of the generated card header.\n"
    )


def repository(root: Path) -> None:
    cards = root / "engine" / "cards" / "cards_1" / "set"
    cards.mkdir(parents=True)
    (cards / "alpha.rs").write_text(card("Alpha"))
    (cards / "beta_gamma.rs").write_text(card("Beta Gamma"))


def test_counts_lists_local_digests_or_reports_missing_calibration(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    repository(tmp_path)
    checks = ["counts:champion"]
    digests = []
    for verifier in ("win", "mac"):
        profile = calibration.Profile(verifier, "a" * 40, "fixture", {}, {})
        setup = count_gate.CalibratedGate(profile, count_gate.Gate("bench", 1, 1.0))
        monkeypatch.setattr(count_gate, "load_gate", lambda _: setup)
        lines = adapter.list_checks("counts", tmp_path)
        assert [line["check"] for line in lines] == checks
        assert {line["digest"] for line in lines} == {profile.digest}
        digests.append(profile.digest)
    assert digests[0] != digests[1]

    def missing(_: Path) -> count_gate.CalibratedGate:
        raise calibration.SetupError("no matching calibration")

    monkeypatch.setattr(count_gate, "load_gate", missing)
    lines = adapter.list_checks("counts", tmp_path)
    assert [line["check"] for line in lines] == checks
    assert all("digest" not in line for line in lines)
    assert "no matching calibration" in capsys.readouterr().err


def test_the_ignite_lint_family_lists_fmt_and_clippy(tmp_path: Path) -> None:
    assert [c["check"] for c in adapter.list_checks("ignite-lint", tmp_path)] == [
        "ignite-lint:fmt",
        "ignite-lint:clippy",
    ]
    manifest = tmp_path / "ignite" / "checks" / "rest.toml"
    manifest.parent.mkdir(parents=True)
    manifest.write_text("[family.ignite-lint]\n")
    assert [c["check"] for c in adapter.list_checks("ignite-lint", tmp_path)] == [
        "ignite-lint:fmt",
        "ignite-lint:clippy",
    ]
    manifest.write_text("[family.ignite-lint]\n[family.ignite-clippy]\n")
    assert [c["check"] for c in adapter.list_checks("ignite-lint", tmp_path)] == [
        "ignite-lint:fmt",
    ]


def test_the_ignite_clippy_family_lists_clippy(tmp_path: Path) -> None:
    assert [c["check"] for c in adapter.list_checks("ignite-clippy", tmp_path)] == [
        "ignite-clippy:clippy",
    ]
    command = adapter.IGNITE_COMMANDS["clippy"]
    assert command[command.index("--target-dir") + 1] == "target/clippy"


def test_a_manifest_from_before_the_lint_split_still_lists_its_three_checks(
    tmp_path: Path,
) -> None:
    # The daemon reads the main checkout's manifest, which may still declare the `ignite`
    # family as this adapter's while a tree holds the newer adapter.
    assert [c["check"] for c in adapter.list_checks("ignite", tmp_path)] == [
        "ignite:fmt",
        "ignite:clippy",
        "ignite:test",
    ]


def test_fuzz_batches_never_overlap(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    state = tmp_path / "ignite" / "fuzz.json"
    starts: list[int] = []
    for _ in range(3):
        names = [check["check"] for check in adapter.next_fuzz(state)]
        assert len(names) == len(set(names)) == 21
        batch = [adapter.parse_fuzz(name) for name in names]
        first = batch[0][1]
        starts.append(first)
        assert [target for target, _, _ in batch] == [
            target
            for target in (
                "session",
                "families",
                "shrink",
                "games",
                "pairs",
                "commander",
                "relations",
            )
            for _ in range(adapter.FUZZ_GROUPS)
        ]
        assert set(batch) == {
            (target, first + offset, games)
            for offset in (0, 200, 400)
            for target, (_, games) in adapter.FUZZ_TARGETS.items()
        }
    assert starts[0] % 4 == 0
    assert starts == [starts[0] + offset for offset in (0, 600, 1200)]

    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    output = subprocess.check_output(
        [sys.executable, "-m", "vellum_tools.ignite.rest", "next", "fuzz"], text=True
    )
    first_check = json.loads(output.splitlines()[0])["check"]
    assert adapter.parse_fuzz(first_check)[1] == starts[-1] + 600


def test_no_fuzz_group_plays_more_seeds_than_it_reserved() -> None:
    assert max(games for _, games in adapter.FUZZ_TARGETS.values()) <= adapter.WIDTH


def test_mixed_fuzz_checks_use_only_their_selected_harness(tmp_path: Path) -> None:
    results = tmp_path / "results.jsonl"
    checks = ["fuzz:session/42+3", "fuzz:games/40+8", "fuzz:relations/50+2"]
    with patch.object(adapter, "cargo", return_value=(0, "")) as cargo:
        adapter.run_fuzz(checks, tmp_path, results)

    selected = [
        ("session_fuzz", "fuzz::", "42", "3"),
        ("search_fuzz", "games::", "40", "8"),
        ("search_fuzz", "relations::", "50", "2"),
    ]
    for call, (harness, pattern, first, games) in zip(
        cargo.call_args_list, selected, strict=True
    ):
        args, root, env = call.args
        assert args[:3] == ["test", "--release", "--locked"]
        assert args[args.index("--test") :] == [
            "--test",
            harness,
            pattern,
            "--",
            "--nocapture",
            "--include-ignored",
        ]
        assert root == tmp_path
        assert env == {
            "CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS": "true",
            "CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS": "true",
            "VELLUM_FUZZ_FIRST_SEED": first,
            "VELLUM_FUZZ_GAMES": games,
            "VELLUM_FUZZ_SECONDS": "200",
        }
    assert [json.loads(line) for line in results.read_text().splitlines()] == [
        {"check": check, "outcome": "pass"} for check in checks
    ]


def test_session_fuzz_reports_before_cargo_finishes(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    results = tmp_path / "results.jsonl"
    failure: str = "first failure fuzz::pool generator 42 seed 17 (human P1): a panic"

    def interrupted() -> Iterator[str]:
        yield "test fuzz::replay ... ok\n"
        yield failure + "\n"
        yield "session fuzz fuzz::shared generator 42 case 1/3 seed 17\n"
        output = capsys.readouterr().out
        assert "test fuzz::replay ... ok" in output
        assert failure in output
        assert "fuzz::shared generator 42 case 1/3" in output

    with patch.object(subprocess, "Popen") as cargo:
        process = cargo.return_value.__enter__.return_value
        process.stdout = interrupted()
        process.wait.return_value = 137
        adapter.run_fuzz(["fuzz:session/42+3"], tmp_path, results)
        assert cargo.call_args.kwargs["stderr"] == subprocess.STDOUT
        # A search ends by itself, with a result, before the audit's 450 seconds stop it.
        assert cargo.call_args.kwargs["env"]["VELLUM_FUZZ_SECONDS"] == "200"
    # The failure is in the results file before the shrink that a time limit can cut short.
    assert [json.loads(line) for line in results.read_text().splitlines()] == [
        {"check": "fuzz:session/42+3", "outcome": "fail", "message": failure}
    ]
    # A completed failure still identifies the first game after many shrink attempts.
    assert adapter.judged(101, failure + "\nseed 12" * 10, "x") == {
        "outcome": "fail",
        "message": failure,
    }


def test_a_failed_engine_search_is_reported_before_the_rest_of_its_tests(
    tmp_path: Path,
) -> None:
    results: Path = tmp_path / "results.jsonl"
    written: list[str] = []

    def slow_after_a_failure() -> Iterator[str]:
        yield "test games::replays ... ok\n"
        yield "test games::random_games_keep_the_invariants ... FAILED\n"
        # A test still running when the command is stopped finds the failure written.
        written.append(results.read_text())
        yield "test games::mirror_games_rarely_stall ... ok\n"

    with patch.object(subprocess, "Popen") as cargo:
        process = cargo.return_value.__enter__.return_value
        process.stdout = slow_after_a_failure()
        process.wait.return_value = 101
        adapter.run_fuzz(["fuzz:games/40+8"], tmp_path, results)
    expected = {
        "check": "fuzz:games/40+8",
        "outcome": "fail",
        "message": "test games::random_games_keep_the_invariants ... FAILED",
    }
    assert [json.loads(line) for line in written[0].splitlines()] == [expected]
    # Cargo's verdict at the end adds no second line for the check.
    assert [json.loads(line) for line in results.read_text().splitlines()] == [expected]


def test_exhaust_yields_a_check_per_card_with_the_card_file_as_input(
    tmp_path: Path,
) -> None:
    repository(tmp_path)
    found = adapter.next_exhaust(tmp_path, tmp_path / "fuzz.json")
    assert found[:2] == [
        {
            "check": "exhaust:alpha/depth6-nodes20000",
            "inputs": ["engine/cards/cards_1/set/alpha.rs"],
        },
        {
            "check": "exhaust:beta-gamma/depth6-nodes20000",
            "inputs": ["engine/cards/cards_1/set/beta_gamma.rs"],
        },
    ]
    assert adapter.card_names(tmp_path)["beta-gamma"] == "Beta Gamma"
    assert adapter.parse_exhaust(found[1]["check"]) == ("beta-gamma", 6, 20000)
    assert adapter.parse_pool(found[1]["check"]) is None


def test_every_listed_exhaust_check_runs(tmp_path: Path) -> None:
    # A split card's header names its first half, so its module name (`fire_ice`) is not its
    # slug. A listed check under the module name never ran and never reported.
    repository(tmp_path)
    (tmp_path / "engine/cards/cards_1/set/fire_ice.rs").write_text(card("Fire"))
    listed = [c["check"] for c in adapter.next_exhaust(tmp_path, tmp_path / "s.json")]
    assert listed[:-1] == [
        f"exhaust:{card}/depth6-nodes20000" for card in ("alpha", "beta-gamma", "fire")
    ]
    results = tmp_path / "results.jsonl"
    ran: list[str] = []

    def search(_: str, env: dict[str, str], __: Path) -> tuple[int, str]:
        ran.append(env["VELLUM_EXHAUST_CARD"])
        return 0, ""

    gone = "exhaust:fire-ice/depth6-nodes20000"
    with patch.object(adapter, "exhaust_test", search):
        adapter.run_exhaust([*listed[:-1], gone], tmp_path, results)
    assert ran == ["Alpha", "Beta Gamma", "Fire"]
    lines = [json.loads(line) for line in results.read_text().splitlines()]
    assert [(line["check"], line["outcome"]) for line in lines] == [
        *((check, "pass") for check in listed[:-1]),
        (gone, "fail"),
    ]


@pytest.mark.parametrize("manual", [False, True])
def test_exhaust_reports_the_failed_test_and_first_panic_line(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    manual: bool,
) -> None:
    repository(tmp_path)
    monkeypatch.chdir(tmp_path)
    results = tmp_path / "ignite-results.jsonl"
    if manual:
        monkeypatch.delenv("IGNITE_RESULTS", raising=False)
    else:
        monkeypatch.setenv("IGNITE_RESULTS", str(results))

    failed = "exhaust::every_scenario::part_00"
    panic = 'Alpha: "generated 15" (Lifelink): a triggered ability resolves differently'
    stdout = (
        f"running 65 tests\ntest {failed} ... FAILED\n"
        + "".join(
            f"test exhaust::every_scenario::part_{i:02} ... ok\n" for i in range(1, 65)
        )
        + f"\nfailures:\n    {failed}\n\ntest result: FAILED. 64 passed; 1 failed\n"
    )
    stderr = (
        f"\nthread '{failed}' (417) panicked at tests/exhaust/departing.rs:120:5:\n"
        f"{panic}\n"
        "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n"
        "error: test failed, to rerun pass `-p vellum_cards --test cards`\n"
    )
    check = "exhaust:alpha/depth6-nodes20000"
    with patch.object(subprocess, "Popen") as cargo:
        process = cargo.return_value.__enter__.return_value
        process.communicate.return_value = (stdout, stderr)
        process.returncode = 101
        assert adapter.main(["run", "exhaust", check]) == int(manual)

    printed = capsys.readouterr().out
    assert json.loads(printed if manual else results.read_text()) == {
        "check": check,
        "outcome": "fail",
        "message": f"{failed}: {panic}",
    }
    if not manual:
        assert printed == ""


def test_exhaust_yields_a_pool_batch_over_fresh_seeds(tmp_path: Path) -> None:
    repository(tmp_path)
    state = tmp_path / "fuzz.json"
    pools = [
        adapter.parse_pool(adapter.next_exhaust(tmp_path, state)[-1]["check"])
        for _ in range(3)
    ]
    assert all(pool and pool[1] == adapter.POOL_GAMES for pool in pools)
    starts = [pool[0] for pool in pools if pool]
    # Each batch starts after the last one's games, and fuzz batches share the reservation.
    assert all(b - a == adapter.POOL_GAMES for a, b in zip(starts, starts[1:]))
    fuzz = adapter.parse_fuzz(adapter.next_fuzz(state)[0]["check"])
    assert fuzz[1] == starts[-1] + adapter.POOL_GAMES
    pool = adapter.parse_pool(adapter.next_exhaust(tmp_path, state)[-1]["check"])
    pool_start = fuzz[1] + 600
    assert pool == (pool_start, adapter.POOL_GAMES)
    after_pool = adapter.parse_fuzz(adapter.next_fuzz(state)[0]["check"])
    assert after_pool[1] == pool_start + adapter.POOL_GAMES


def test_a_regression_family_has_no_next(tmp_path: Path) -> None:
    with pytest.raises(ValueError):
        adapter.next_checks("counts", tmp_path)


def test_scale_results_are_named_for_the_family() -> None:
    line = json.dumps(
        {"check": "pytest:tools/tests/test_scale.py::t", "outcome": "pass"}
    )
    assert adapter.renamed([line]) == [
        {"check": "scale:tools/tests/test_scale.py::t", "outcome": "pass"}
    ]


# --- the count gate ---

GATE = """\
import json
import os
import sys
from collections.abc import Callable, Sequence
from pathlib import Path

mode = os.environ.get("FAKE_GATE")
if mode == "cannot":
    print("no vellum-bench VM: run just bench-count once", file=sys.stderr)
    sys.exit(125)
ok = mode != "fail"
args = sys.argv[1:]
if "--measure" in args:
    idx = args.index("--measure")
    result = {"measured": 995 if ok else 1010, "bar": 1000, "ok": ok,
              "message": "ok" if ok else "over",
              "verifier": "cygnus", "calibration": "windows-digest", "recorded": True}
    Path(args[idx + 1]).write_text(json.dumps(result))
for i, arg in enumerate(args):
    if arg == "--family":
        name = args[i + 1]
        print(f"bench: family {name}: ratio", file=sys.stderr)
        print(f"bench: verdict {name}: {'pass' if ok else 'fail'}", file=sys.stderr)
sys.exit(0 if ok else 1)
"""


@pytest.fixture
def gate(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    script = tmp_path / "gate.py"
    script.write_text(GATE)
    monkeypatch.setattr(
        adapter,
        "count_gate_command",
        lambda *args: [sys.executable, str(script), *args],
    )
    return script


def lines(results: Path) -> list[dict[str, str]]:
    return [json.loads(t) for t in results.read_text().splitlines()]


def test_a_passing_count_is_a_pass_and_never_files_when_it_is_not_a_tip(
    tmp_path: Path, gate: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.delenv("FAKE_GATE", raising=False)
    monkeypatch.delenv("IGNITE_CLASS", raising=False)
    trended: list[tuple[str | None, int, int, bool, str, str]] = []
    monkeypatch.setattr(
        count_trend,
        "report_at",
        lambda head, measured, bar, ok, store, verifier, digest: trended.append(
            (head, measured, bar, ok, verifier, digest)
        )
        or ([], None),
    )
    results = tmp_path / "results.jsonl"
    adapter.run_counts([adapter.ROLLOUTS], tmp_path, results)
    assert lines(results) == [{"check": "counts:champion", "outcome": "pass"}]
    assert trended == [(None, 995, 1000, True, "cygnus", "windows-digest")]


def test_a_count_over_the_bar_fails_with_the_gates_message(
    tmp_path: Path, gate: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("FAKE_GATE", "fail")
    monkeypatch.setattr(count_trend, "report_at", lambda *a, **k: ([], None))
    results = tmp_path / "results.jsonl"
    adapter.run_counts([adapter.ROLLOUTS], tmp_path, results)
    assert lines(results) == [
        {
            "check": "counts:champion",
            "outcome": "fail",
            "message": "over",
            "recorded": True,
        }
    ]


def test_a_gate_that_cannot_run_is_incomplete_with_the_reason(
    tmp_path: Path, gate: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("FAKE_GATE", "cannot")
    results = tmp_path / "results.jsonl"
    adapter.run_counts([adapter.ROLLOUTS], tmp_path, results)
    found = lines(results)
    assert [(r["check"], r["outcome"]) for r in found] == [
        ("counts:champion", "incomplete")
    ]
    assert all(r["message"].startswith("cannot-run: no vellum-bench VM") for r in found)


# --- the trend files its tickets through `ignite ticket` ---


def test_the_trend_files_a_count_creep_ticket_and_fails_nothing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    calls: list[list[str]] = []

    def ignite(args: list[str], **kwargs: object) -> subprocess.CompletedProcess[str]:
        calls.append(args)
        return subprocess.CompletedProcess[str](
            args, 0, "[]" if args[2] == "list" else "Tnew1"
        )

    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    monkeypatch.setattr(subprocess, "run", ignite)
    history = count_trend.history_path("mac", "lima")
    history.parent.mkdir(parents=True)
    history.write_text(
        count_trend.dump(count_trend.Record("old", 1_000_000, 1_100_000)) + "\n"
    )
    monkeypatch.setattr(
        count_trend, "proper_ancestor", lambda head: lambda c: c == "old"
    )
    monkeypatch.setattr(
        count_trend, "rust_commits", lambda old, new: ["abc1234 feat: x"]
    )

    def trend(measured: int, bar: int, verifier: str, digest: str) -> list[str]:
        found = {
            "verifier": verifier,
            "calibration": digest,
            "measured": measured,
            "bar": bar,
            "ok": True,
        }
        return count_trend.report_found("newcommit", found, adapter.IgniteTickets())

    windows = trend(1_005_000, 1_005_000, "pc", "wsl")
    recalibrated = trend(1_005_000, 1_005_000, "mac", "new-lima")
    assert windows == recalibrated == []
    assert all(call[2] == "list" for call in calls)
    calls.clear()
    said = trend(1_005_000, 1_100_000, "mac", "lima")
    assert any("count creep" in line and "filed Tnew1" in line for line in said)
    assert calls[0][1:5] == ["ticket", "list", "--label", "count-creep:lima"]
    filed = next(
        call for call in calls if call[2] == "create" and call[3].startswith("Win back")
    )
    assert filed[1:4] == [
        "ticket",
        "create",
        "Win back the rollout benchmark's creeping instruction count",
    ]
    assert "count-creep,count-creep:lima,tier:high" in filed
    assert count_trend.load(history.read_text())[-1] == count_trend.Record(
        "newcommit", 1_005_000, 1_100_000
    )


def test_a_comment_after_reading_the_ticket_blocks_the_close(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    detail: dict[str, object] = {"id": "T1234", "comments": [], "history": []}
    sequence: int = 7

    def ignite(args: list[str], **kwargs: object) -> subprocess.CompletedProcess[str]:
        assert args[-1] == "--json"
        if args[2] == "show":
            assert args[3:-1] == ["T1234", "--comments", "--history"]
            return subprocess.CompletedProcess[str](args, 0, json.dumps(detail))
        assert args[2] == "batch"
        batch = json.loads(Path(args[3]).read_text())
        if not batch["ops"]:
            return subprocess.CompletedProcess[str](
                args, 0, json.dumps({"results": [], "seq": sequence})
            )
        assert batch["ops"] == [{"op": "close", "id": "T1234", "reason": "recovered"}]
        assert batch["if"] == [{"seq": 7}]
        code = 0 if batch["if"] == [{"seq": sequence}] else 5
        return subprocess.CompletedProcess[str](args, code, '{"results": []}')

    monkeypatch.setattr(subprocess, "run", ignite)
    store = adapter.IgniteTickets()
    assert store.inspect_issues("T1234") == (7, [detail])
    sequence += 1
    assert not store.close_issues(7, {"T1234": "recovered"})


def test_a_missing_ticket_client_files_nothing_and_raises_nothing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("IGNITE_BIN", str(tmp_path / "absent"))
    tickets = adapter.IgniteTickets()
    assert tickets.list_issues("--label", "count-creep") == []
    assert tickets.create_issue(title="t", body="b", priority="2", labels="x")[0] != 0


def test_only_a_clean_tip_tree_stores_a_count(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("IGNITE_CLASS", "land")
    assert adapter.verified_commit(tmp_path) is None
    monkeypatch.setenv("IGNITE_CLASS", "tip")
    monkeypatch.setattr(adapter, "git", lambda root, *args: "")
    assert adapter.verified_commit(tmp_path) is None  # No commit to name.
    monkeypatch.setattr(
        adapter, "git", lambda root, *args: "dirty" if args[0] == "status" else "abc"
    )
    assert adapter.verified_commit(tmp_path) is None
    monkeypatch.setattr(
        adapter, "git", lambda root, *args: "" if args[0] == "status" else "abc"
    )
    assert adapter.verified_commit(tmp_path) == "abc"


def test_judged_follows_cargos_exit_codes() -> None:
    assert adapter.judged(0, "", "x") == {"outcome": "pass"}
    assert adapter.judged(101, "thread panicked at seed 7", "x") == {
        "outcome": "fail",
        "message": "thread panicked at seed 7",
    }
    assert adapter.judged(137, "", "x") is None


@pytest.mark.parametrize("compatible", [True, False])
def test_exhaust_replays_use_compatible_release_units_and_run_again(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, compatible: bool
) -> None:
    """Exercise Cargo's feature and freshness decisions with a local, dependency-free fixture."""
    product = tomllib.loads((CHECKS / "rest.toml").read_text())["product"][
        "exhaust-tests"
    ]
    producer = tmp_path / "producer"
    checkout: Path = tmp_path / "checkout"
    engine = producer / product["dir"]
    (engine / "tests").mkdir(parents=True)
    (engine / ".cargo").mkdir()
    (engine / ".cargo/config.toml").write_text('[build]\nbuild-dir = "../target"\n')
    (engine / "Cargo.toml").write_text(
        '[package]\nname = "vellum_cards"\nversion = "0.1.0"\nedition = "2021"\n'
        "[features]\nother = []\n"
    )
    (engine / "tests/cards.rs").write_text(
        "mod exhaust { #[test] #[ignore] fn every_scenario() {\n"
        "    assert!(cfg!(debug_assertions));\n"
        '    assert!(!cfg!(feature = "other"));\n'
        '    assert_eq!(std::env::var("VELLUM_EXHAUST_CARD").unwrap(), "Alpha");\n'
        "} }\n"
    )
    monkeypatch.setenv("CARGO_NET_OFFLINE", "true")
    subprocess.run(["cargo", "generate-lockfile"], cwd=engine, check=True)
    build = product["build"].split()
    if not compatible:
        build.extend(["--features", "other"])
    subprocess.run(build, cwd=engine, check=True)

    # The lease restores the pack under a different checkout path. Both shared
    # release directories were omitted to fit the initial disk budget.
    producer.rename(checkout)
    (target,) = product["outputs"]
    # Where Cargo puts the test executable inside its build directory varies
    # (`release/deps`, or `release/build/<package>/<hash>/out`), so search it all.
    assert any((checkout / target / "release").rglob("cards-*"))
    assert not (checkout / "target/release").exists()
    assert not (checkout / "engine/target/release").exists()

    # Ask Cargo which units it reused on the actual replay command.
    cargo: Callable[..., tuple[int, str]] = adapter.cargo
    fresh: list[bool] = []

    def replay(args: Sequence[str], root: Path, env: dict[str, str]) -> tuple[int, str]:
        code, output = cargo([*args[:1], "--message-format=json", *args[1:]], root, env)
        for line in output.splitlines():
            if line.startswith('{"reason":"compiler-artifact"'):
                fresh.append(json.loads(line)["fresh"])
        return code, output

    def run(card: str) -> tuple[int, str]:
        return adapter.exhaust_test(
            "exhaust::every_scenario", {"VELLUM_EXHAUST_CARD": card}, checkout
        )

    with patch.object(adapter, "cargo", replay):
        code, output = run("Alpha")
        assert code == 0, output
        assert fresh == [compatible]
        code, output = run("Beta")
        assert code != 0 and "test result: FAILED" in output
        assert fresh == [compatible, True]


def test_a_failed_ignite_clippy_keeps_the_lines_that_name_its_lints(
    tmp_path: Path,
) -> None:
    output = """    Checking ignite_core v0.1.0
error: unneeded `return` statement
 --> crates/ignite_core/src/time.rs:4:5
  |
4 |     return 1;
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#needless_return
  = note: `-D clippy::needless-return` implied by `-D warnings`

error[E0308]: mismatched types
error: could not compile `ignite_core` (lib) due to 2 previous errors
"""
    done = subprocess.CompletedProcess([], 101, "", output)
    results = tmp_path / "results.jsonl"
    with patch.object(subprocess, "run", return_value=done):
        adapter.run_ignite(["ignite-clippy:clippy"], tmp_path, results)
    [line] = map(json.loads, results.read_text().splitlines())
    assert line["outcome"] == "fail"
    said = line["message"].splitlines()
    assert said[0] == "error: unneeded `return` statement"
    assert said[1] == "--> crates/ignite_core/src/time.rs:4:5"
    assert any(part.endswith("index.html#needless_return") for part in said)
    assert "error[E0308]: mismatched types" in said
    assert "4 |     return 1;" not in said
