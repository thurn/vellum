"""Check recording inputs, interface windows and replay batches."""

from __future__ import annotations

import fnmatch
import hashlib
import json
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import cache_prune, paths
from vellum_tools.client import pack, trend
from vellum_tools.ignite import RESULTS_ENV, Result
from vellum_tools.ignite import client as adapter
from vellum_tools.ignite import interface_matrix

MANIFEST: Path = paths.REPO / "ignite" / "checks" / "client.toml"


def manifest() -> dict[str, dict[str, dict[str, object]]]:
    return tomllib.loads(MANIFEST.read_text())


@pytest.fixture(autouse=True)
def fake_pack_for_replay_commands(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(pack, "record", lambda *_: Path("stub-pack"))
    monkeypatch.setattr(pack, "interface_manifest", lambda _: "")
    # A listing builds the headless binaries when `record` is missing. No test compiles them.
    monkeypatch.setattr(adapter, "build", lambda *_, **__: 0)


def test_recording_families_inherit_the_clients_runtime_crate_inputs() -> None:
    checks = manifest()
    for name in adapter.RECORDING_FAMILIES:
        family = checks["family"][name]
        build = "client-frames" if name in adapter.FRAME_FAMILIES else "client-headless"
        product = cast(list[str], checks["product"][build]["inputs"])
        assert build in cast(list[str], family["needs"]), name
        inputs = cast(list[str], family["inputs"])
        # A raw crate tree overrides the library selector and hashes its integration tests.
        assert not any(
            pattern.startswith("crate:")
            or re.fullmatch(r"engine/crates(?:/[^/*]+)?(?:/\*\*)?", pattern)
            for pattern in [*product, *inputs]
        ), name
        assert {
            pattern for pattern in inputs if pattern.startswith("engine/cards/")
        } == {
            "engine/cards/*/Cargo.toml",
            "engine/cards/*/build.rs",
            "engine/cards/*/lib.rs",
        }


def test_recording_input_source_check_reports_missing_runtime_build_inputs(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    config = tmp_path / "ignite/checks/client.toml"
    config.parent.mkdir(parents=True)
    config.write_text(
        MANIFEST.read_text()
        .replace('  "crate-lib:vellum_record",\n', "", 1)
        .replace('needs = ["python-env", "client-headless"]', 'needs = ["python-env"]')
        .replace('needs = ["python-env", "client-frames"]', 'needs = ["python-env"]')
    )
    monkeypatch.setattr(adapter.paths, "REPO", tmp_path)
    (result,) = adapter.source_run(["client-source:recording-inputs"])
    assert result.outcome == "fail"
    assert (
        "product.client-headless is missing crate-lib:vellum_record" in result.message
    )
    for name in adapter.RECORDING_FAMILIES:
        build = "client-frames" if name in adapter.FRAME_FAMILIES else "client-headless"
        assert f"{name} must need the {build} product" in result.message


def test_recording_input_source_check_accepts_current_declarations() -> None:
    assert adapter.recording_inputs(paths.REPO) == []
    checks = {entry.check for entry in adapter.LISTS["client-source"]()}
    assert "client-source:recording-inputs" in checks


def test_a_recording_reads_the_cards_either_seat_saw_and_no_other() -> None:
    names = {
        "Counterspell": "engine/cards/a/lea/counterspell.rs",
        "Island": "engine/cards/a/lea/island.rs",
        "Fable of the Mirror-Breaker": "engine/cards/b/neo/fable_of_the_mirror_breaker.rs",
        "Double Major": "engine/cards/c/stx/double_major.rs",
    }
    exported = {
        "counterspell/cast": [
            '{"objects":[{"name":"Counterspell"}]}',
            '{"hand":[{"name":"Island"},{"name":"Counterspell"}]}',
        ],
        "verbs-zones": ['{"text":"no card here"}'],
    }
    seen = {
        recording: set().union(*(pack.names_in(text, names) for text in texts))
        for recording, texts in exported.items()
    }
    found = adapter.recording_cards(seen, names, {})
    assert found == {
        "counterspell/cast": [
            "engine/cards/a/lea/counterspell.rs",
            "engine/cards/a/lea/island.rs",
        ],
        "verbs-zones": [],
    }
    assert not any("double_major" in c for cards in found.values() for c in cards)


def test_an_agents_fixture_reads_its_whole_deck_and_a_fuzz_deck_every_card() -> None:
    files = ["engine/cards/a/lea/counterspell.rs", "engine/cards/a/lea/island.rs"]
    defined: list[dict[str, object]] = [
        {
            "name": "opening-play",
            "decks": ["legacy-jeskai-control", "legacy-jeskai-control"],
        },
        {"name": "fuzzed", "decks": ["fuzz:3", "legacy-jeskai-control"]},
        {"name": "game-over", "board": "game-over"},
    ]
    decks = {
        "legacy-jeskai-control": "Deck\n4 Counterspell\n",
    }
    found = pack.fixture_decks(defined, decks, files)
    assert found == {
        "opening-play": {"engine/cards/a/lea/counterspell.rs"},
        "fuzzed": set(files),
    }
    cards = adapter.recording_cards({"opening-play": set()}, {}, found)
    assert cards == {"opening-play": ["engine/cards/a/lea/counterspell.rs"]}


def test_interface_results_follow_each_tests_outcome() -> None:
    output: dict[str, object] = {
        "results": [
            {"test": "client:a/you/1440x900", "outcome": "pass"},
            {"test": "client:b/you/1440x900", "outcome": "fail"},
        ],
        "faults": [{"test": "client:b/you/1440x900", "rule": "reachable"}],
        "deferred": 0,
        "over_limits": ["a/you/1440x900 drew 900 frames, over `most_frames` 800"],
    }
    wanted = ["a/you/1440x900", "b/you/1440x900", "c/you/1440x900"]
    results = adapter.interface_results(output, wanted)
    outcomes = {r.check: r.outcome for r in results}
    assert outcomes == {
        "client-interface:a/you/1440x900": "pass",
        "client-interface:b/you/1440x900": "fail",
    }
    assert "reachable" in results[1].message


INTERFACE_TESTS = (
    "spec/moment/you/1440x900",
    "spec/moment/you/1440x900/japanese",
    "spec/moment/opponent/375x647/doubled",
    "spec/moment/opponent/852x393@1.2345679",
)


@pytest.fixture
def interface_checkout(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    data = tmp_path / "data/client"
    (data / "profiles").mkdir(parents=True)
    (data / "test-faults").mkdir(parents=True)
    monkeypatch.setattr(adapter.paths, "REPO", tmp_path)
    monkeypatch.setattr(adapter, "cards_by_recording", lambda: {})
    examples = [
        ("desktop", [1440.0, 900, 1.0], {}),
        ("phone", [375, 647, 1], {"shorter_side_below": 500, "touch": True}),
        (
            "landscape",
            [852, 393, 1.23456789],
            {"shorter_side_below": 500, "orientation": "landscape"},
        ),
    ]
    for name, window, conditions in examples:
        profile = {
            "name": name,
            "hud": {"padding": 12},
            "test_matrix": {"usual_window": 0, "windows": [window]},
            **conditions,
        }
        (data / "profiles" / f"{name}.json").write_text(json.dumps(profile))
    monkeypatch.setattr(adapter, "test_names", lambda: list(INTERFACE_TESTS))
    return data


def interface_digests() -> dict[str, str]:
    return {item.check: item.digest for item in adapter.interface_list()}


def test_interface_listing_keys_cards_by_recording(
    interface_checkout: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    unrelated = "spec/other/you/1440x900"
    monkeypatch.setattr(adapter, "test_names", lambda: [*INTERFACE_TESTS, unrelated])
    card = "engine/cards/cards_1993/lea/counterspell.rs"
    monkeypatch.setattr(adapter, "cards_by_recording", lambda: {"spec/moment": [card]})
    inputs = {item.check: item.inputs for item in adapter.interface_list()}
    assert all(inputs[f"client-interface:{name}"] == [card] for name in INTERFACE_TESTS)
    assert inputs[f"client-interface:{unrelated}"] == []


def test_interface_fault_digests_follow_only_each_scenes_allowance(
    interface_checkout: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    faults_dir: Path = interface_checkout / "test-faults"
    monkeypatch.setattr(
        adapter, "test_names", lambda: [f"{name}/you/1440x900" for name in "abc"]
    )

    def listing(entries: dict[str, object]) -> dict[str, str]:
        (faults_dir / "1440x900.json").write_text(json.dumps({"tests": entries}))
        return interface_digests()

    first = listing(
        {"client:a/you/1440x900": {"z": 2, "a": 1}, "client:b/you/1440x900": {"x": 1}}
    )
    reordered = listing(
        {"client:b/you/1440x900": {"x": 1}, "client:a/you/1440x900": {"a": 1, "z": 2}}
    )
    assert first == reordered
    profile = {
        "name": "desktop",
        "hud": {"padding": 12},
        "test_matrix": {"usual_window": 0},
    }
    conditions = [
        ["landscape", 500, "landscape", False, None],
        ["phone", 500, None, True, [[375, 647, 1]]],
        ["desktop", None, None, False, None],
    ]
    for name, allowance in [("a", {"a": 1, "z": 2}), ("c", None)]:
        expected = json.dumps(
            [allowance, "desktop", profile, conditions],
            sort_keys=True,
            separators=(",", ":"),
        )
        assert (
            first[f"client-interface:{name}/you/1440x900"]
            == hashlib.sha256(expected.encode("utf-8")).hexdigest()
        )
    removed = listing({"client:b/you/1440x900": {"x": 1}})
    assert {name for name in first if first[name] != removed[name]} == {
        "client-interface:a/you/1440x900"
    }
    changed = listing(
        {"client:b/you/1440x900": {"x": 2}, "client:c/you/1440x900": {"x": 1}}
    )
    assert {name for name in removed if removed[name] != changed[name]} == {
        "client-interface:b/you/1440x900",
        "client-interface:c/you/1440x900",
    }


def test_adding_a_desktop_window_keeps_existing_digests(
    interface_checkout: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    first = interface_digests()
    desktop = interface_checkout / "profiles/desktop.json"
    profile = json.loads(desktop.read_text())
    profile["test_matrix"]["windows"].append([1680, 900, 2.0])
    desktop.write_text(json.dumps(profile))
    added = "spec/moment/you/1680x900@2"
    monkeypatch.setattr(adapter, "test_names", lambda: [*INTERFACE_TESTS, added])
    after = interface_digests()
    assert (
        after.pop(f"client-interface:{added}")
        == first["client-interface:spec/moment/you/1440x900"]
    )
    assert after == first


def test_a_window_with_its_own_safe_area_keys_its_checks_by_it(
    interface_checkout: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    first = interface_digests()
    desktop = interface_checkout / "profiles/desktop.json"
    profile = json.loads(desktop.read_text())
    profile["test_matrix"]["windows"].append(
        {"window": [1728, 1117, 2], "safe_area": [32, 0, 0, 0]}
    )
    desktop.write_text(json.dumps(profile))
    added = "spec/moment/you/1728x1117@2"
    monkeypatch.setattr(adapter, "test_names", lambda: [*INTERFACE_TESTS, added])
    after = interface_digests()
    notched = after.pop(f"client-interface:{added}")
    assert notched != first["client-interface:spec/moment/you/1440x900"]
    assert after == first

    profile["test_matrix"]["windows"][-1]["safe_area"] = [38, 0, 0, 0]
    desktop.write_text(json.dumps(profile))
    moved = interface_digests()
    assert moved.pop(f"client-interface:{added}") != notched
    assert moved == first


def test_desktop_tuning_changes_only_desktop_digests(interface_checkout: Path) -> None:
    first = interface_digests()
    desktop = interface_checkout / "profiles/desktop.json"
    profile = json.loads(desktop.read_text())
    profile["hud"]["padding"] = 24
    desktop.write_text(json.dumps(profile))
    after = interface_digests()
    assert {name for name in first if first[name] != after[name]} == {
        f"client-interface:{name}" for name in INTERFACE_TESTS[:2]
    }


@pytest.mark.parametrize(
    "field,value",
    [("shorter_side_below", 550), ("orientation", "portrait"), ("touch", False)],
)
def test_profile_selection_changes_every_digest(
    interface_checkout: Path, field: str, value: object
) -> None:
    first = interface_digests()
    phone = interface_checkout / "profiles/phone.json"
    profile = json.loads(phone.read_text())
    profile[field] = value
    phone.write_text(json.dumps(profile))
    after = interface_digests()
    assert {name for name in first if first[name] != after[name]} == set(first)


def test_touch_windows_affect_profile_selection(interface_checkout: Path) -> None:
    first = interface_digests()
    phone = interface_checkout / "profiles/phone.json"
    profile = json.loads(phone.read_text())
    profile["test_matrix"]["windows"].append([600, 1000, 1])
    phone.write_text(json.dumps(profile))
    after = interface_digests()
    assert {name for name in first if first[name] != after[name]} == set(first)


def test_interface_digest_inputs_are_required_in_the_gate() -> None:
    family = manifest()["family"]["client-interface"]
    assert family["digest_changes_run_in_gate"] is True
    assert family["digest_inputs"] == [
        "data/client/test-faults/*.json",
        "data/client/profiles/*.json",
        "engine/cards/*/*/*.rs",
    ]


def test_interface_fault_keys_name_each_window_and_variant() -> None:
    """An allowance edit forces only the checks at the window or variant its file is named
    after, never every check: with a profile edit in the same change, a key over every check
    forced every check of the profile."""
    keys = cast(
        dict[str, list[str]],
        manifest()["family"]["client-interface"]["digest_gate_inputs"],
    )
    faults = "data/client/test-faults"
    fault_keys = {
        check: paths_
        for check, paths_ in keys.items()
        if any(p.startswith(f"{faults}/") for p in paths_)
    }
    labels: list[str] = []
    for name in ("desktop", "phone", "landscape"):
        profile = json.loads(
            (paths.REPO / f"data/client/profiles/{name}.json").read_text()
        )
        for entry in profile["test_matrix"]["windows"]:
            width, height, scale = entry["window"] if isinstance(entry, dict) else entry
            labels.append(f"{width}x{height}" + ("" if scale == 1 else f"@{scale:g}"))
    expected = {
        f"client-interface:*/**/{label}": [f"{faults}/{label}.json"] for label in labels
    } | {
        f"client-interface:*/**/{variant}": [f"{faults}/*-{variant}.json"]
        for variant in adapter.INTERFACE_VARIANTS
    }
    assert fault_keys == expected
    # Every allowance file is one of those keys' files, so none is left without a trigger.
    patterns = [p for paths_ in fault_keys.values() for p in paths_]
    for file in (paths.REPO / faults).glob("*.json"):
        path = file.relative_to(paths.REPO).as_posix()
        assert any(fnmatch.fnmatchcase(path, p) for p in patterns), path


def test_interface_shared_inputs_exclude_faults_and_cover_other_client_json() -> None:
    families = manifest()["family"]
    faults = "data/client/test-faults/1024x640.json"
    for name in ("client-interface", adapter.FRAME_LIMITS_FAMILY):
        inputs = cast(list[str], families[name]["inputs"])
        assert not any(fnmatch.fnmatchcase(faults, pattern) for pattern in inputs), name

    inputs = cast(list[str], families["client-interface"]["inputs"])
    for file in (paths.REPO / "data/client").glob("*.json"):
        path = file.relative_to(paths.REPO).as_posix()
        # The prompt word counts are a `client-test` expectation; no replay reads them.
        if file.name != "prompt-words.json":
            assert any(fnmatch.fnmatchcase(path, pattern) for pattern in inputs), path


def test_frame_limits_have_a_separate_native_family_with_all_card_inputs(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    families = manifest()["family"]
    aggregate = families[adapter.FRAME_LIMITS_FAMILY]
    assert "client-headless" in cast(list[str], aggregate["needs"])
    assert "data/client/profiles/**" in cast(list[str], aggregate["inputs"])
    config = tomllib.loads((paths.REPO / "ignite.toml").read_text())
    # The family's frame limits are calibrated per GPU, so some machine whose OS the family
    # lists must enroll it, or no tip ever runs it.
    platforms = aggregate["platforms"]
    assert isinstance(platforms, list)
    assert any(
        machine["os"] in platforms
        and adapter.FRAME_LIMITS_FAMILY in machine.get("families", [])
        for machine in config["machine"].values()
    )
    monkeypatch.setattr(
        adapter,
        "test_names",
        lambda: ["a/you/1440x900", "a/you/393x759", "b/you/1440x900"],
    )
    monkeypatch.setattr(
        adapter,
        "cards_by_recording",
        lambda: {"a": ["card-a"], "b": ["card-a", "card-b"], "c": ["card-c"]},
    )
    assert [entry.check for entry in adapter.LISTS["client-interface"]()] == [
        "client-interface:a/you/1440x900",
        "client-interface:a/you/393x759",
        "client-interface:b/you/1440x900",
    ]
    assert adapter.LISTS[adapter.FRAME_LIMITS_FAMILY]() == [
        adapter.Listed(adapter.FRAME_LIMITS, ["card-a", "card-b"])
    ]


@pytest.mark.parametrize(
    ("family", "suite", "runner", "checks", "outcome"),
    [
        (
            adapter.FRAME_LIMITS_FAMILY,
            "corpus",
            "frame_limits_run",
            [adapter.FRAME_LIMITS],
            "pass",
        ),
        (
            "client-gate",
            "boards",
            "gate_run",
            ["client-gate:pay-default", "client-gate:stress-255"],
            "fail",
        ),
    ],
)
def test_budget_exploration_runs_only_its_verified_checkout(
    family: str,
    suite: str,
    runner: str,
    checks: list[str],
    outcome: str,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    tmp_path: Path,
) -> None:
    output = tmp_path / "results.jsonl"
    monkeypatch.setenv(RESULTS_ENV, str(output))
    monkeypatch.setattr(trend, "current_commit", lambda: "a" * 40)
    assert adapter.main([family, "next"]) == 0
    (listing,) = capsys.readouterr().out.splitlines()
    check = json.loads(listing)["check"]
    assert check == f"{family}:{suite}/" + "a" * 40

    def run(wanted: list[str]) -> list[Result]:
        assert wanted == checks
        return [
            Result(name, outcome if index == len(wanted) - 1 else "pass", "over budget")
            for index, name in enumerate(wanted)
        ]

    monkeypatch.setattr(adapter, runner, run)
    monkeypatch.setattr(adapter, "gate_boards", lambda: ["pay-default", "stress-255"])
    assert adapter.main([family, "run", check]) == int(outcome == "fail")

    monkeypatch.setattr(trend, "current_commit", lambda: "b" * 40)
    assert adapter.main([family, "run", check]) == 0
    measured, skipped = [json.loads(line) for line in output.read_text().splitlines()]
    assert measured["check"] == skipped["check"] == check
    assert measured["outcome"] == outcome
    if outcome == "fail":
        assert measured["message"] == "client-gate:stress-255: over budget"
    assert skipped["outcome"] == "incomplete"
    assert "b" * 40 in skipped["message"]


def test_frame_limits_distinguish_missing_samples_from_verdicts(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
) -> None:
    output = tmp_path / "results.jsonl"
    monkeypatch.setenv(RESULTS_ENV, str(output))
    cases: list[tuple[dict[str, object], int, list[dict[str, str]]]] = [
        ({}, 0, []),
        ({"tests": 0, "over_limits": []}, 0, []),
        ({"tests": 2, "over_limits": []}, 0, [{"outcome": "pass"}]),
        (
            {"tests": 2, "over_limits": ["median exceeded"]},
            1,
            [{"outcome": "fail", "message": "median exceeded"}],
        ),
    ]
    report: dict[str, object]

    def replay(arguments: list[str]) -> dict[str, object]:
        assert arguments == ["--frame-limits"]
        return report

    monkeypatch.setattr(adapter, "replay_output", replay)
    for report, status, expected in cases:
        output.write_text("")
        assert (
            adapter.main([adapter.FRAME_LIMITS_FAMILY, "run", adapter.FRAME_LIMITS])
            == status
        )
        assert [json.loads(line) for line in output.read_text().splitlines()] == [
            {"check": adapter.FRAME_LIMITS, **row} for row in expected
        ]


def test_a_batch_across_recordings_runs_only_its_recordings(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
) -> None:
    calls: list[tuple[list[str], str | None]] = []

    def fake(
        command: list[str],
        cwd: Path = adapter.WORKSPACE,
        input: str | None = None,
        stderr: int | None = None,
    ) -> subprocess.CompletedProcess[str]:
        calls.append((command[1:], input))
        rows = [
            {"test": f"client:{name}", "outcome": "pass"}
            for name in (input or "").splitlines()
        ]
        return subprocess.CompletedProcess(
            command, 0, json.dumps({"results": rows}), ""
        )

    monkeypatch.setattr(adapter, "run_out", fake)
    output = tmp_path / "results.jsonl"
    monkeypatch.setenv(RESULTS_ENV, str(output))
    names = [
        "a/you/1440x900",
        "a/you/1440x900/doubled",
        "a/you/1440x900/japanese",
        "a/you/1440x900/@150",
        "card/moment/opponent/375x647/doubled",
    ]
    checks = [f"client-interface:{name}" for name in names]
    assert adapter.main(["client-interface", "run", *checks]) == 0
    assert calls == [(["test", "--tests-file", "-", "--json"], "\n".join(names))]
    assert [json.loads(line) for line in output.read_text().splitlines()] == [
        {"check": check, "outcome": "pass"} for check in checks
    ]


def test_window_stages_keep_breakpoints_failures_and_named_witnesses(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    names = [
        f"story/{crate}/sample/you/{size}"
        for crate in ("kit_ui", "kit_space")
        for size in (
            "375x647",
            "1600x900@2",
            "1180x820@2",
            "5120x1440",
            "393x759",
            "1440x900",
        )
    ]
    monkeypatch.setattr(adapter, "test_names", lambda: names)
    monkeypatch.setattr(adapter, "cards_by_recording", lambda: {})
    monkeypatch.setattr(adapter, "card_names", lambda: {})
    monkeypatch.setattr(adapter, "fixture_deck_cards", lambda _names: {})
    path = tmp_path / "history.json"
    monkeypatch.setenv("IGNITE_STAGE_HISTORY", str(path))
    path.write_text(
        json.dumps(
            {
                "failed_30d": [f"client-interface-nightly:{names[5]}"],
                "changed_paths": ["client/crates/kit_ui/src/lib.rs"],
            }
        )
    )

    def checks(stage: str) -> list[str]:
        return [entry.check.split(":", 1)[1] for entry in adapter.interface_list(stage)]

    assert checks("gate") == names[:2]
    assert checks("candidate") == [names[i] for i in (0, 2, 3, 5, 6, 8, 9)]
    monkeypatch.setattr(
        adapter,
        "test_names",
        lambda: [*names, names[5] + "/doubled", names[5].replace("/you/", "/them/")],
    )
    assert adapter.main(["client-interface", "list", "--stage", "candidate"]) == 0
    rows = [json.loads(line) for line in capsys.readouterr().out.splitlines()]
    assert len(rows) == 9
    # Admission cannot rotate out any selected candidate variant.
    assert all(row.get("candidate_required") is True for row in rows)
    gate_rows = adapter.interface_list("gate")
    assert not any(getattr(row, "candidate_required", False) for row in gate_rows)
    monkeypatch.setattr(adapter, "test_names", lambda: names)
    for stage in ("nightly", "author", "legacy"):
        assert checks(stage) == names
    path.write_text(
        json.dumps(
            {
                "required": [f"client-interface:{names[-1]}"],
                "changed_paths": ["data/client/profiles/phone.json"],
            }
        )
    )
    gate = checks("gate")
    assert names[-1] in gate and names[4] in gate and names[0] in gate
    assert checks("candidate") == names
    from vellum_tools.ignite.interface_matrix import windows
    import struct

    sizes = windows(paths.REPO, "gate", frozenset({"data/client/profiles/phone.json"}))
    short = [min(struct.unpack("<3f", s)[:2]) for s in sizes]
    assert any(400 <= side < 500 for side in short) and any(
        500 <= side < 800 for side in short
    )


def test_a_changed_rule_lists_every_recording_at_the_two_plain_windows(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    sample = [
        "tokens/you/1440x900",
        "tokens/you/375x647",
        "story/game_hud/phone-only/you/375x647",
        "card/moment/opponent/1440x900",
    ]
    others = [
        "tokens/opponent/1440x900",
        "tokens/you/1440x900/japanese",
        "tokens/you/375x647/@150",
        "tokens/you/5120x1440",
    ]
    monkeypatch.setattr(adapter, "test_names", lambda: [*sample, *others])
    monkeypatch.setattr(adapter, "cards_by_recording", lambda: {})
    monkeypatch.setattr(adapter, "card_names", lambda: {})
    monkeypatch.setattr(adapter, "fixture_deck_cards", lambda _names: {})
    path: Path = tmp_path / "history.json"
    monkeypatch.setenv("IGNITE_STAGE_HISTORY", str(path))

    def sampled(stage: str, changed: str) -> set[str]:
        path.write_text(json.dumps({"failed_30d": [], "changed_paths": [changed]}))
        assert adapter.main(["client-interface", "list", "--stage", stage]) == 0
        rows = [json.loads(line) for line in capsys.readouterr().out.splitlines()]
        return {
            row["check"].removeprefix("client-interface:")
            for row in rows
            if row.get("rule_sample")
        }

    rule = "client/crates/game_probe/src/agent/asking.rs"
    assert sampled("gate", rule) == set(sample)
    # The desktop window is not one the gate lists for another change.
    assert "tokens/you/1440x900" not in sampled("gate", "client/crates/kit_ui/a.rs")
    # Trains and author requests keep their own selections.
    assert sampled("candidate", rule) == set()
    assert sampled("author", rule) == set()


def test_the_rule_inputs_name_the_interface_rules() -> None:
    patterns = cast(list[str], manifest()["family"]["client-interface"]["rule_inputs"])
    rules = list((paths.REPO / "client/crates/game_probe/src/agent").glob("*.rs"))
    assert rules
    for file in rules:
        path = file.relative_to(paths.REPO).as_posix()
        assert any(fnmatch.fnmatchcase(path, p) for p in patterns), path


def test_one_client_batch_groups_the_same_recording_and_seat(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    calls: list[list[str]] = []

    def replay(args: list[str], input: str) -> dict[str, object]:
        calls.append(input.splitlines())
        return {"results": [{"test": t, "outcome": "pass"} for t in calls[-1]]}

    monkeypatch.setattr(adapter, "replay_output", replay)
    names = ["a/you/375x647", "b/you/375x647", "a/you/1440x900/doubled"]
    checks = [f"client-interface-nightly:{n}" for n in names]
    result = adapter.interface_run(checks, adapter.NIGHTLY_INTERFACE, group=True)
    assert calls == [[names[0], names[2], names[1]]]
    assert [item.check for item in result] == checks


def test_a_command_that_names_checks_records_and_lists_only_their_groups(
    interface_checkout: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    recorded: list[tuple[str, ...]] = []
    asked: list[tuple[tuple[str, ...], str | None]] = []

    def record(_: Path, *selection: str) -> Path:
        recorded.append(selection)
        return Path("part-pack" if selection else "full-pack")

    def names(*groups: str) -> list[str]:
        asked.append((groups, os.environ.get(pack.PACK_ENV)))
        return list(INTERFACE_TESTS)

    def cards(*groups: str) -> dict[str, list[str]]:
        asked.append((groups, os.environ.get(pack.PACK_ENV)))
        return {}

    monkeypatch.delenv(pack.PACK_ENV, raising=False)
    monkeypatch.setattr(pack, "record", record)
    monkeypatch.setattr(adapter, "test_names", names)
    monkeypatch.setattr(adapter, "cards_by_recording", cards)
    for stage in ("author", "legacy"):
        listing = ["client-interface", "list", "--stage", stage, "spec"]
        assert adapter.main(listing) == 0
    rows = [json.loads(line)["check"] for line in capsys.readouterr().out.splitlines()]
    assert rows == 2 * [f"client-interface:{name}" for name in INTERFACE_TESTS]
    assert recorded == 2 * [("--groups", "spec")]
    assert asked == 4 * [(("spec",), "part-pack")]
    assert pack.PACK_ENV not in os.environ

    # A run finds the groups in the names of its checks.
    played: list[str | None] = []

    def replay(*_: object, **__: object) -> dict[str, object]:
        played.append(os.environ.get(pack.PACK_ENV))
        return {"results": []}

    monkeypatch.setattr(adapter, "replay_output", replay)
    run = ["client-interface", "run", "--stage", "author"]
    few = ["client-interface:b/moment/you/375x647", "client-interface:a/you/375x647"]
    standalone = ["client-interface:story/kit_ui/sample/you/375x647"]
    many = [
        f"client-interface:card-{n}/moment/you/375x647"
        for n in range(interface_matrix.MOST_RECORDINGS + 1)
    ]
    assert adapter.main([*run, *few]) == 0
    assert adapter.main([*run, *standalone]) == 0
    assert adapter.main([*run, *many]) == 0
    assert recorded[2:] == [("--recordings", "a", "b/moment"), ()]
    assert played == ["part-pack", None, "full-pack"]
    assert pack.PACK_ENV not in os.environ


@pytest.mark.usefixtures("interface_checkout")
def test_ungrouped_listing_tracks_the_current_generated_replays(
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    old: str = "spec/generated-1-old/you/375x647"
    new: str = "spec/generated-1-new/you/375x647"
    missing: str = "spec/required/you/375x647"
    family: str = "client-interface"
    generated: str = old

    def manifest(_: Path) -> str:
        return "".join(
            f"{adapter.recording_of(name)}\t0\t2\n" for name in (generated, missing)
        )

    def names() -> list[str]:
        entries = pack.manifest_entries(Path(os.environ[pack.MANIFEST_ENV]).read_text())
        return [f"{name}/you/375x647" for name, _ in sorted(entries)]

    monkeypatch.setattr(pack, "interface_manifest", manifest)
    monkeypatch.setattr(adapter, "test_names", names)
    monkeypatch.setattr(adapter, "card_names", lambda: {})
    monkeypatch.setattr(adapter, "fixture_deck_cards", lambda _: {})

    def selection() -> set[str]:
        assert adapter.main([family, "list", "--stage", "author"]) == 0
        rows = capsys.readouterr().out.splitlines()
        return {json.loads(row)["check"] for row in rows}

    assert selection() == {f"{family}:{old}", f"{family}:{missing}"}

    generated = new
    checks = selection()
    assert checks == {f"{family}:{new}", f"{family}:{missing}"}

    def replay(_: list[str], wanted: str) -> dict[str, object]:
        assert set(wanted.splitlines()) == {new, missing}
        return {"results": [{"test": new, "outcome": "pass"}]}

    monkeypatch.setattr(adapter, "replay_output", replay)
    monkeypatch.delenv("IGNITE_RESULTS", raising=False)
    run_args = [family, "run", "--stage", "author", *sorted(checks)]
    assert adapter.main(run_args) == 0
    # Ignite treats a requested check with no result as incomplete.
    result = json.loads(capsys.readouterr().out)
    assert result == {"check": f"{family}:{new}", "outcome": "pass"}


def test_the_interface_groups_cover_every_list_of_the_full_pack(tmp_path: Path) -> None:
    data = tmp_path / "data/client"
    (data / "conventions").mkdir(parents=True)
    (data / "corpus.txt").write_text("fork/copy\nfork/generated-0\n")
    (data / "conventions/pay.json").write_text(
        json.dumps({"entries": {"a": {"recording": "opt/scry"}, "b": {"open": "x"}}})
    )
    (data / "fixtures.json").write_text(
        json.dumps({"fixtures": [{"name": "verbs-zones"}]})
    )
    assert interface_matrix.interface_groups(tmp_path) == {
        "groups": ["fork", "opt", "screen", "story", "verbs-zones"],
        "reserved": ["stress-1024", "stress-stack", "stress-verbs"],
    }


def test_changes_to_cache_and_corpus_tools_select_no_interface_check() -> None:
    """Neither how old packs are evicted nor how the corpus list is updated can change what a
    replay finds."""
    checks = manifest()
    family = checks["family"]["client-interface"]
    # `python-env`, the other product it needs, reads only the Python project files.
    products = [checks["product"]["client-headless"]]
    patterns = [
        pattern
        for entry in [family, *products]
        for pattern in cast(list[str], entry["inputs"])
    ]
    changed = [
        "tools/src/vellum_tools/cache_prune.py",
        "tools/src/vellum_tools/client/corpus.py",
        "tools/tests/test_cache_prune.py",
        "data/efficiency-changes.json",
    ]
    assert [
        (path, p) for path in changed for p in patterns if fnmatch.fnmatch(path, p)
    ] == []
    assert "tools/src/vellum_tools/client/pack.py" in patterns


def test_a_failure_to_prune_the_cache_does_not_end_a_recording(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    def broken() -> None:
        raise ValueError("no such limit")

    monkeypatch.undo()
    monkeypatch.setattr(cache_prune, "prune_hourly", broken)
    made = pack.record(Path(sys.executable), "-c", "print('made.bin')")
    assert made == Path("made.bin")
