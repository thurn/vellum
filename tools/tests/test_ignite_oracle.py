"""The oracle check families' adapter: check names, each check's own input, the seeds `next`
yields and how the oracles' reports become results. None of these tests needs the oracles.
"""

from __future__ import annotations

import contextlib
import functools
import json
import os
import subprocess
import sys
import zipfile
from collections.abc import Iterable, Mapping, Sequence
from pathlib import Path
from types import SimpleNamespace
from typing import IO, cast

import pytest

from vellum_tools.ignite import oracle as adapter
from vellum_tools.ignite import oracle_seeds


def repo_with_lists(root: Path, divergences: list[dict[str, str]]) -> Path:
    (root / "data").mkdir()
    (root / "data" / "oracle-divergences.json").write_text(json.dumps(divergences))
    (root / "data" / "oracle-unconfirmed.json").write_text("[]")
    (root / "data" / "oracle-exporter-gaps.json").write_text("[]")
    return root


ENTRIES: list[dict[str, object]] = [
    {"card": "Trinket Mage", "name": "finds an artifact"},
    {"card": "Trinket Mage", "name": "finds nothing"},
    {"card": "Dandân", "name": "attacks / blocks + more"},
]


def digests(root: Path, exports: dict[str, str]) -> dict[str, str]:
    return {
        str(line["check"]): str(line["digest"])
        for line in adapter.lines("oracle", ENTRIES, exports, root)
    }


def test_a_check_per_scenario_and_engine_whose_names_round_trip(tmp_path: Path) -> None:
    root = repo_with_lists(tmp_path, [])
    exports = {f"{e['card']} / {e['name']}": "x" for e in ENTRIES}
    names = list(digests(root, exports))
    assert len(names) == len(ENTRIES) * len(adapter.ENGINES)
    assert not any(c.isspace() for name in names for c in name)
    parsed = {adapter.parse_name(name) for name in names}
    assert parsed == {
        (str(e["card"]), str(e["name"]), engine)
        for e in ENTRIES
        for engine in adapter.ENGINES
    }


def test_a_digest_changes_with_its_own_export_and_list_entries_only(
    tmp_path: Path,
) -> None:
    root = repo_with_lists(tmp_path, [])
    exports = {f"{e['card']} / {e['name']}": "x" for e in ENTRIES}
    before = digests(root, exports)
    after = digests(root, {**exports, "Trinket Mage / finds nothing": "y"})
    changed = {name for name in before if before[name] != after[name]}
    assert {adapter.parse_name(n)[:2] for n in changed} == {
        ("Trinket Mage", "finds nothing")
    }
    assert len(changed) == 2

    (root / "data" / "oracle-divergences.json").write_text(
        json.dumps(
            [
                {
                    "oracle": "xmage",
                    "card": "Dandân",
                    "scenario": "attacks / blocks + more",
                    "cr": "CR 1",
                    "reason": "the oracle is wrong",
                }
            ]
        )
    )
    listed = digests(root, exports)
    assert {n for n in before if before[n] != listed[n]} == {
        "oracle:Dand%C3%A2n/attacks+%2F+blocks+%2B+more/xmage"
    }


def test_a_harness_edit_changes_only_its_own_engines_digests(tmp_path: Path) -> None:
    """An edit to the Forge harness once reran every XMage check too, since every harness
    file entered every digest."""
    root = repo_with_lists(tmp_path, [])
    for files in adapter.ENGINE_SIDES.values():
        for name in files:
            (root / name).parent.mkdir(parents=True, exist_ok=True)
            (root / name).write_text("class A {}")
    exports = {f"{e['card']} / {e['name']}": "x" for e in ENTRIES}
    before = digests(root, exports)
    (root / adapter.ENGINE_SIDES["forge"][0]).write_text("class B {}")
    after = digests(root, exports)
    changed = {adapter.parse_name(n)[2] for n in before if before[n] != after[n]}
    assert changed == {"forge"}
    assert len([n for n in before if before[n] != after[n]]) == len(ENTRIES)


def fake_oracles(monkeypatch: pytest.MonkeyPatch) -> list[tuple[int, int]]:
    """Stubs out the oracles and the dump: seed s gives "Generated s" unless s is a multiple of
    three, which the runner refuses. Returns the (count, seed) of each dump."""
    dumps: list[tuple[int, int]] = []

    def dump(
        repo: Path,
        count: int,
        seed: int | None = None,
        names: object = None,
        *,
        cards: Iterable[str] = (),
        pairs: int = 0,
        windows: int = 0,
        checkpoints: bool = False,
    ) -> list[dict[str, str]]:
        assert checkpoints
        if cards:
            return [
                {"card": card, "name": "finds + nothing / (yet)!"}
                for card in cards
                if card != "No scenario"
            ]
        assert seed is not None
        dumps.append((count, seed))
        source, length = (
            ("Pair", pairs)
            if pairs
            else ("Window", windows) if windows else ("Generated", count)
        )
        return [
            {"card": adapter.GENERATED, "name": f"{source} {s}"}
            for s in range(seed, seed + length)
            if s % 3
        ]

    monkeypatch.setattr(adapter.oracles, "require_built", lambda: None)
    monkeypatch.setattr(adapter, "dump", dump)
    monkeypatch.setattr(
        adapter,
        "exported",
        lambda entries, indices=None: {
            f"{e['card']} / {e['name']}": "x" for e in entries
        },
    )
    return dumps


def fake_named_dump(
    monkeypatch: pytest.MonkeyPatch, entries: Sequence[Mapping[str, object]]
) -> None:
    """The scenarios a run of regression checks dumps."""
    lines = [json.dumps(entry).encode() for entry in entries]
    monkeypatch.setattr(
        adapter.oracle_listing, "named_dump", lambda *_: ("exporter", lines)
    )


def test_next_fills_each_source_and_reserves_fresh_seeds(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    fake_oracles(monkeypatch)
    monkeypatch.setattr(
        adapter,
        "card_paths",
        lambda _: {"Trinket Mage": "", "Ponder": "", "No scenario": ""},
    )
    root = repo_with_lists(tmp_path, [])
    state = tmp_path / "state.json"
    seen: set[str] = set()
    for _ in range(3):
        found = [
            str(line["check"])
            for line in adapter.next_checks("oracle-generated", root, state, 8)
        ]
        assert len(set(found)) == 16
        cards = [name for name in found if name.startswith("oracle-generated:card-")]
        assert len(cards) == 4
        assert all("No+scenario" not in name for name in cards)
        assert sum(name.startswith("oracle-generated:pair-") for name in found) == 4
        assert sum(name.startswith("oracle-generated:window-") for name in found) == 4
        seeded = set(found) - set(cards)
        assert not seen & seeded
        seen |= seeded
        for name in found:
            card, scenario, engine = adapter.parse_name(name)
            assert (
                adapter.check_name(
                    "oracle-generated", {"card": card, "name": scenario}, engine
                )
                == name
            )
            entries, _, results = oracle_seeds.selected(
                functools.partial(adapter.dump, root, checkpoints=True),
                {name: (card, scenario, engine)},
            )
            assert entries == [{"card": card, "name": scenario}]
            assert not results
    assert adapter.list_checks("oracle-generated", root) == []


def test_run_plays_the_seeds_its_checks_name(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    dumps = fake_oracles(monkeypatch)
    names = ["oracle-generated:41/xmage", "oracle-generated:44/forge"]
    entries, wanted, failed = oracle_seeds.selected(
        functools.partial(adapter.dump, tmp_path, checkpoints=True),
        {name: adapter.parse_name(name) for name in names},
    )
    assert dumps == [(4, 41)]
    assert failed == []
    assert [e["name"] for e in entries] == ["Generated 41", "Generated 44"]
    assert wanted == {
        "Generated / Generated 41": {"xmage"},
        "Generated / Generated 44": {"forge"},
    }


def test_a_seed_that_gives_no_scenario_still_gets_a_result(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    fake_oracles(monkeypatch)
    check = "oracle-generated:42/forge"
    entries, _, results = oracle_seeds.selected(
        functools.partial(adapter.dump, tmp_path, checkpoints=True),
        {check: adapter.parse_name(check)},
    )
    assert entries == []
    assert [(r["check"], r["outcome"]) for r in results] == [
        ("oracle-generated:42/forge", "pass")
    ]


def scenario(name: str, **fields: object) -> dict[str, object]:
    return {"card": "Trinket Mage", "name": name, **fields}


def test_reports_become_results_for_the_checks_named_only() -> None:
    result: dict[str, object] = {
        "scenarios": [
            scenario("passes", status="pass"),
            scenario("stale", status="pass", stale_allowlist=True),
            scenario(
                "known", status="allowlisted", cr="CR 701.23b", reason="XMage is wrong"
            ),
            scenario("cannot", status="unsupported", reason="XMage lacks Mind Bend"),
            scenario("breaks", status="fail", failures=["life 20, expected 18"]),
            scenario("not named", status="fail", failures=["x"]),
        ]
    }
    names = ["passes", "stale", "known", "cannot", "breaks", "missing"]
    wanted = {f"Trinket Mage / {n}": {"forge"} for n in names}
    lines = adapter.report("oracle", "forge", result, wanted)
    by_name = {adapter.parse_name(line["check"])[1]: line for line in lines}
    assert set(by_name) == {"passes", "stale", "known", "cannot", "breaks"}
    assert by_name["passes"] == {
        "check": "oracle:Trinket+Mage/passes/forge",
        "outcome": "pass",
    }
    assert by_name["stale"]["outcome"] == "pass"
    assert "oracle-divergences.json" in by_name["stale"]["message"]
    assert by_name["known"]["outcome"] == "pass"
    assert "XMage is wrong" in by_name["known"]["message"]
    assert by_name["cannot"] == {
        "check": "oracle:Trinket+Mage/cannot/forge",
        "outcome": "pass",
        "message": "unsupported: XMage lacks Mind Bend",
    }
    assert by_name["breaks"]["outcome"] == "fail"
    assert by_name["breaks"]["message"] == "life 20, expected 18"
    # The xmage checks were not named, so the forge report gives none of them.
    assert adapter.report("oracle", "xmage", result, wanted) == []


def test_a_stale_exporter_gap_is_reported_without_failing() -> None:
    line = adapter.verdict(scenario("x", status="pass"), stale_gap=True)
    assert line["outcome"] == "pass"
    assert "oracle-exporter-gaps.json" in line["message"]


def test_a_random_scenario_lists_the_card_files_it_draws(tmp_path: Path) -> None:
    root = repo_with_lists(tmp_path, [])
    generated: dict[str, object] = {
        "card": adapter.GENERATED,
        "name": "Generated 27",
        "setup": {
            "step": "PrecombatMain",
            "players": [
                {
                    "hand": ["Ugin's Labyrinth"],
                    "battlefield": [{"card": "Island", "tapped": False}],
                    "library": ["Island", "Island"],
                },
                {"hand": ["A card with no file"], "graveyard": []},
            ],
        },
    }
    files = {
        "Ugin's Labyrinth": "engine/cards/c/mh3/ugins_labyrinth.rs",
        "Island": "engine/cards/c/lea/island.rs",
        "Trinket Mage": "engine/cards/c/fd/trinket_mage.rs",
    }
    entries = [ENTRIES[0], generated]
    exports = {f"{e['card']} / {e['name']}": "x" for e in entries}
    found = {
        str(line["check"]): line.get("inputs")
        for line in adapter.lines("oracle", entries, exports, root, files)
    }
    for engine in adapter.ENGINES:
        assert found[f"oracle:Generated/Generated+27/{engine}"] == [
            "engine/cards/c/lea/island.rs",
            "engine/cards/c/mh3/ugins_labyrinth.rs",
        ]
        # A card's own scenario names no inputs of its own.
        assert found[f"oracle:Trinket+Mage/finds+an+artifact/{engine}"] is None


def test_compile_forge_harness_caches_until_source_changes(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    from vellum_tools import oracle_runner

    java_home = tmp_path / "jdk"
    jar = tmp_path / "forge.jar"
    jar.write_bytes(b"jar-bytes")
    harness = tmp_path / "VellumForgeHarness.java"
    harness.write_text("class VellumForgeHarness {}\n")
    out: Path = tmp_path / "classes"

    invocations: list[list[str]] = []

    def fake_run(cmd: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        invocations.append(cmd)
        cls = out / "vellum" / "VellumForgeHarness.class"
        cls.parent.mkdir(parents=True, exist_ok=True)
        cls.write_bytes(b"bytecode")
        return subprocess.CompletedProcess[str](cmd, 0, "", "")

    monkeypatch.setattr(oracle_runner.subprocess, "run", fake_run)

    oracle_runner.compile_forge_harness(java_home, jar, harness, out)
    oracle_runner.compile_forge_harness(java_home, jar, harness, out)
    assert len(invocations) == 1

    harness.write_text("class VellumForgeHarness { int x; }\n")
    oracle_runner.compile_forge_harness(java_home, jar, harness, out)
    assert len(invocations) == 2


def test_run_xmage_tests_reuses_cached_classpath_and_parses_results(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    from vellum_tools import oracle_runner

    java_home: Path = tmp_path / "jdk"
    xmage: Path = tmp_path / "xmage"
    (xmage / "Mage.Tests").mkdir(parents=True)
    root: Path = tmp_path / "root"
    root.mkdir()
    src_dir: Path = tmp_path / "src"
    src_dir.mkdir()
    (src_dir / "VellumScenarioTest.java").write_text("class VellumScenarioTest {}\n")
    (src_dir / "BoltVellumTest.java").write_text("class BoltVellumTest {}\n")
    log: Path = tmp_path / "xmage.log"
    log.write_text("")

    # Seed a cached classpath so Maven is not invoked.
    junit: Path = tmp_path / "junit.jar"
    junit.write_bytes(b"")
    (root / "xmage-test.cp").write_text(f"{junit}\n")
    # The stamp names the pin and both directories, as `xmage_classpath` writes it.
    (root / "xmage-test.cp.stamp").write_text(f"pin-1 {xmage} {root}\n")

    calls: list[list[str]] = []
    run_argv: list[str] = []

    def fake_run(cmd: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        calls.append(cmd)
        argfile = Path(cmd[-1].removeprefix("@"))
        args = [line.strip().strip('"') for line in argfile.read_text().splitlines()]
        if cmd[0].endswith("javac"):
            out_dir = Path(args[args.index("-d") + 1])
            if out_dir.parent == root / "xmage-bases":
                pkg = out_dir / "org" / "mage" / "test" / "vellum"
                pkg.mkdir(parents=True, exist_ok=True)
                (pkg / "VellumScenarioTest.class").write_bytes(b"1")
                (pkg / "VellumXmageRunner.class").write_bytes(b"2")
            else:
                pkg = out_dir / "org" / "mage" / "test" / "vellum"
                pkg.mkdir(parents=True, exist_ok=True)
                (pkg / "BoltVellumTest.class").write_bytes(b"3")
                (pkg / "BoltVellumTest$1.class").write_bytes(b"4")
        else:
            run_argv[:] = args
            results_path = Path(args[args.index(oracle_runner.XMAGE_RUNNER_CLASS) + 1])
            results_path.write_text(
                json.dumps(
                    {
                        "BoltVellumTest.s01_pass": None,
                        "BoltVellumTest.s02_fail": "life 20, expected 17",
                    }
                )
            )
        return subprocess.CompletedProcess[str](cmd, 0, "", "")

    monkeypatch.setattr(oracle_runner.subprocess, "run", fake_run)

    def play(side: str) -> dict[tuple[str, str], str | None]:
        return oracle_runner.run_xmage_tests(
            java_home,
            xmage,
            "pin-1",
            root,
            lambda *a: ["mvn", *a],
            src_dir,
            ["BoltVellumTest"],
            log,
            side,
        )

    outcomes = play("side-1")
    assert outcomes == {
        ("BoltVellumTest", "s01_pass"): None,
        ("BoltVellumTest", "s02_fail"): "life 20, expected 17",
    }
    # 1 base javac + 1 test javac + 1 java run; no mvn call.
    assert len(calls) == 3

    # The run loads the cached classes from outside its class path and uses its archive.
    run_args = list(run_argv)
    base = root / "xmage-bases" / "side-1"
    archive = next(a for a in run_args if a.startswith("-XX:SharedArchiveFile="))
    assert archive.startswith(f"-XX:SharedArchiveFile={root / 'cds' / 'xmage-'}")
    classpath = run_args[run_args.index("-cp") + 1]
    assert str(base.with_suffix(".jar")) in classpath.split(os.pathsep)
    assert str(base) not in classpath.split(os.pathsep)
    cached = list((root / "xmage-classes").iterdir())
    assert len(cached) == 1
    assert sorted(p.name for p in (cached[0] / "org/mage/test/vellum").iterdir()) == [
        "BoltVellumTest$1.class",
        "BoltVellumTest.class",
    ]
    assert run_args[-1] == str(cached[0])

    # Second run reuses the compiled base classes and the cached test class (only the java run).
    assert play("side-1") == outcomes
    assert len(calls) == 4
    assert archive in run_argv and run_argv[-1] == run_args[-1]

    # A different harness can use the machine between two batches of the first one.
    assert play("side-2") == outcomes
    assert len(calls) == 7
    assert play("side-1") == outcomes
    assert len(calls) == 8
    assert archive in run_argv and run_argv[-1] == run_args[-1]

    # Replacing a dependency invalidates the base, tests and class archive together.
    junit.write_bytes(b"replacement")
    assert play("side-1") == outcomes
    assert len(calls) == 11
    assert run_argv[-1] != run_args[-1]
    assert archive not in run_argv


def test_a_run_loads_a_directory_of_classes_from_a_jar(tmp_path: Path) -> None:
    from vellum_tools import oracle_runner

    classes = tmp_path / "test-classes"
    (classes / "org").mkdir(parents=True)
    (classes / "org" / "A.class").write_bytes(b"1")
    empty = tmp_path / "classes"
    empty.mkdir()
    jar = tmp_path / "junit.jar"
    jar.write_bytes(b"")
    parts = oracle_runner._jars(
        os.pathsep.join(map(str, [classes, empty, jar])), tmp_path, "pin-1"
    )
    # The JVM writes no class archive while a directory with files is on the class path.
    assert not any(Path(part).is_dir() for part in parts)
    assert parts[1:] == [str(jar)]
    assert zipfile.ZipFile(parts[0]).namelist() == ["org/A.class"]


def test_xmage_classpath_naming_a_moved_cache_is_resolved_again(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    """A cached classpath whose paths no longer exist (the cache directory moved) is resolved
    again with Maven, even though the XMage pin is unchanged."""
    from vellum_tools import oracle_runner

    xmage = tmp_path / "xmage"
    (xmage / "Mage.Tests").mkdir(parents=True)
    root = tmp_path / "root"
    root.mkdir()
    log = tmp_path / "xmage.log"
    (root / "xmage-test.cp").write_text(f"{tmp_path / 'old-cache' / 'junit.jar'}\n")
    (root / "xmage-test.cp.stamp").write_text(f"pin-1 {xmage} {root}\n")
    junit: Path = tmp_path / "junit.jar"
    junit.write_bytes(b"")

    def fake_run(cmd: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        output = next(a for a in cmd if a.startswith("-Dmdep.outputFile="))
        Path(output.removeprefix("-Dmdep.outputFile=")).write_text(str(junit))
        return subprocess.CompletedProcess[str](cmd, 0, "", "")

    monkeypatch.setattr(oracle_runner.subprocess, "run", fake_run)
    cp = oracle_runner.xmage_classpath(
        xmage, "pin-1", root, lambda *a: ["mvn", *a], tmp_path / "jdk", log
    )
    assert cp.split(os.pathsep)[-1] == str(junit)
    assert (root / "xmage-test.cp").read_text().strip() == cp


def test_xmage_classpath_cache_ignores_unbuilt_maven_target_directories(
    tmp_path: Path,
) -> None:
    """The cached classpath starts with `Mage.Tests/target` directories that only a Maven build
    makes. A run that never builds with Maven used to find them missing, discard the cache and
    run `mvn` again every time."""
    from vellum_tools import oracle_runner

    xmage = tmp_path / "xmage"
    root = tmp_path / "root"
    root.mkdir()
    jar = tmp_path / "dep.jar"
    jar.write_bytes(b"")
    unbuilt = [xmage / "Mage.Tests" / "target" / d for d in ("test-classes", "classes")]
    cp = os.pathsep.join([*map(str, unbuilt), str(jar)])
    (root / "xmage-test.cp").write_text(cp + "\n")
    (root / "xmage-test.cp.stamp").write_text(f"pin {xmage} {root}\n")

    def no_mvn(*_args: str) -> list[str]:
        raise AssertionError("the cached classpath should have been reused")

    found = oracle_runner.xmage_classpath(
        xmage, "pin", root, no_mvn, tmp_path, tmp_path / "log"
    )
    assert found == cp


def fake_listing(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, fresh: bool = False
) -> None:
    """Lists `ENTRIES` as the dump's lines, with the export cache under `tmp_path`, and with a
    new exporter key for each listing when `fresh`."""
    import secrets

    def dump(
        *args: object, page: int | None = None, pages: bool = False
    ) -> list[bytes]:
        lines = [(json.dumps(e) + "\n").encode() for e in ENTRIES]
        if page is not None:
            lines.append(f"# {len(lines)} false\n".encode())
        return lines

    monkeypatch.setattr(adapter, "binary", lambda _: Path(__file__))
    monkeypatch.setattr(adapter, "dump_lines", dump)
    monkeypatch.setattr(adapter.oracles, "root", lambda: tmp_path)
    monkeypatch.setattr(adapter.oracles, "require_built", lambda: None)
    monkeypatch.setattr(
        adapter.oracle_listing,
        "exporter_key",
        (lambda *_: secrets.token_hex()) if fresh else (lambda *_: "exporter"),
    )


def test_scoped_oracle_lists_filter_before_export_and_protect_repair_witnesses(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    repo = repo_with_lists(tmp_path, [])
    edited = "engine/cards/c/abc/dandan.rs"
    files = {"Dandân": edited, "Trinket Mage": "engine/cards/c/def/trinket_mage.rs"}
    monkeypatch.setattr(adapter, "card_paths", lambda _: files)
    # A new exporter key for each listing, so each one exports what it chose.
    fake_listing(monkeypatch, tmp_path, fresh=True)
    exports: list[list[dict[str, object]]] = []

    def export(
        entries: list[dict[str, object]], indices: object = None, **_: object
    ) -> dict[str, str]:
        exports.append(entries)
        return {adapter.oracle_exports.label(e): "x" for e in entries}

    monkeypatch.setattr(adapter, "exported", export)
    path = tmp_path / "history.json"
    monkeypatch.setenv("IGNITE_STAGE_HISTORY", str(path))
    first = adapter.check_name("oracle", ENTRIES[0], "forge")
    second = adapter.check_name("oracle", ENTRIES[1], "xmage")
    path.write_text(
        json.dumps({"changed_paths": [edited], "scores": {first: 1, second: 3}})
    )
    gate = adapter.list_checks("oracle", repo, "gate")
    assert len(gate) == 2 and all(line["inputs"] == [edited] for line in gate)
    assert exports[-1] == ENTRIES[-1:]
    monkeypatch.setattr(adapter, "SAMPLE_SCENARIOS", 1)
    adapter.list_checks("oracle", repo, "candidate")
    assert exports[-1] == ENTRIES[1:2]
    path.write_text(
        json.dumps({"required": [first], "changed_paths": [], "scores": {second: 3}})
    )
    for stage in ("gate", "candidate"):
        adapter.list_checks("oracle", repo, stage)
        assert exports[-1] == ENTRIES[:1]
    for stage in ("legacy", "author", "nightly"):
        assert len(adapter.list_checks("oracle-nightly", repo, stage)) == 6
        assert exports[-1] == ENTRIES
    monkeypatch.setenv("IGNITE_GATE_PATHS", "[]")
    path.write_text(json.dumps({"changed_paths": [edited]}))
    assert adapter.list_checks("oracle", repo, "gate") == []
    monkeypatch.setenv("IGNITE_GATE_PATHS", "{}")
    with pytest.raises(ValueError):
        adapter.list_checks("oracle", repo, "gate")


def test_candidate_reports_each_exporter_limit_alongside_real_failures(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    # A protected family cannot defer failures as harness advisories. Exercise the
    # candidate command with both a new and a previously reported exporter limit.
    cases = [
        scenario("new", status="unsupported", reason="unsupported setup"),
        scenario("repeat", status="unsupported", reason="a random choice"),
        scenario("unknown", status="unsupported"),
        scenario("blank", status="unsupported", reason="  "),
        scenario("mixed", status="unsupported", reason="setup", failures=["life 18"]),
        scenario("gap", status="fail", failure="stored gap"),
        scenario("comparison", status="fail", failure="life 20, expected 18"),
        scenario("known", status="allowlisted", reason="recorded divergence"),
        scenario("played", status="pass"),
    ]
    names = [
        adapter.check_name("oracle", entry, "forge")
        for entry in [*cases, scenario("missing")]
    ]
    history = tmp_path / "history.json"
    history.write_text(json.dumps({"failed_30d": [names[1]]}))
    results = tmp_path / "results"
    monkeypatch.setenv("IGNITE_STAGE_HISTORY", str(history))
    monkeypatch.setenv("IGNITE_RESULTS", str(results))
    monkeypatch.setattr(adapter.oracles, "root", lambda: tmp_path)
    monkeypatch.setattr(adapter.oracles, "require_built", lambda: None)
    fake_named_dump(monkeypatch, cases)
    monkeypatch.setattr(
        adapter.oracle_prepared,
        "prepare",
        lambda *_, **__: adapter.oracle_exports.Exports([], [], []),
    )
    monkeypatch.setattr(
        adapter.oracles, "check_forge", lambda *args: {"scenarios": cases}
    )
    monkeypatch.setattr(
        adapter.oracles,
        "exporter_gaps",
        lambda: {("forge", "Trinket Mage", "gap"): {"gap": "recorded"}},
    )
    assert adapter.main(["run", "oracle", "--stage", "candidate", *names]) == 0
    rows = [json.loads(line) for line in results.read_text().splitlines()]
    assert [row["check"] for row in rows] == names[:-1]
    assert all("advisory" not in row for row in rows)
    by_name = {adapter.parse_name(row["check"])[1]: row for row in rows}
    assert by_name["new"]["message"] == "unsupported: unsupported setup"
    assert by_name["repeat"]["message"] == "unsupported: a random choice"
    assert by_name["mixed"]["message"] == "life 18"
    assert by_name["comparison"]["message"] == "life 20, expected 18"
    for name in ("comparison", "unknown", "blank", "mixed"):
        assert by_name[name]["outcome"] == "fail"
    for name in ("new", "repeat", "gap", "known", "played"):
        assert by_name[name]["outcome"] == "pass"


def test_a_prior_failure_does_not_change_the_candidate_digest(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo: Path = repo_with_lists(tmp_path, [])
    monkeypatch.setattr(adapter, "card_paths", lambda _: {})
    fake_listing(monkeypatch, tmp_path)
    monkeypatch.setattr(
        adapter,
        "exported",
        lambda entries, indices=None, **_: {
            adapter.oracle_exports.label(e): "x" for e in entries
        },
    )
    history = tmp_path / "history.json"
    monkeypatch.setenv("IGNITE_STAGE_HISTORY", str(history))
    history.write_text(json.dumps({"changed_paths": [], "failed_30d": []}))

    def listed(stage: str) -> dict[str, object]:
        return {
            str(line["check"]): line["digest"]
            for line in adapter.list_checks("oracle", repo, stage)
        }

    before = listed("candidate")
    failed = adapter.check_name("oracle", ENTRIES[0], "xmage")
    nightly = failed.replace("oracle:", "oracle-nightly:", 1)
    for recorded in (failed, nightly):
        history.write_text(json.dumps({"changed_paths": [], "failed_30d": [recorded]}))
        assert listed("candidate") == before
    assert listed("legacy") == listed("nightly") == before


DUPLICATE_METHOD = """\
class VellumScenarioTest {
    void selectBlockers() {}
    void selectBlockers() {}
}
"""


def run_with_harness(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    harness: str | None,
    failure: str | None = None,
) -> list[dict[str, str]]:
    """Runs one XMage and one Forge check with `check_xmage` compiling `harness` as the base
    class (a missing checkout when None), and returns the result lines. A fake `javac` fails
    on a source that defines a method twice, as the real one does. With `failure`, the real
    `check_xmage` runs instead, over an XMage that fails its one test with that message.
    """
    import re

    from vellum_tools import oracle_runner

    fake_oracles(monkeypatch)
    fake_named_dump(monkeypatch, ENTRIES)
    source: Path = tmp_path / "VellumScenarioTest.java"
    runner = tmp_path / "VellumXmageRunner.java"
    runner.write_text("class VellumXmageRunner {}\n")
    if harness is not None:
        source.write_text(harness)
    monkeypatch.setattr(oracle_runner.xmage_java, "BASE", source)
    monkeypatch.setattr(oracle_runner, "XMAGE_RUNNER_SRC", runner)

    def javac(cmd: list[str], **kwargs: object) -> subprocess.CompletedProcess[str]:
        text = source.read_text()
        names = re.findall(r"void (\w+)\(", text)
        stdout = cast(IO[str], kwargs["stdout"])
        for name in {n for n in names if names.count(n) > 1}:
            stdout.write(
                f"{source}:3: error: method {name}() is already defined in class "
                "VellumScenarioTest\n"
            )
        return subprocess.CompletedProcess(
            cmd, 1 if len(set(names)) < len(names) else 0
        )

    def check_xmage(_prepared: object, log: Path) -> dict[str, object]:
        if harness is None:
            raise adapter.oracles.StepFailed("xmage not built at its pin")
        oracle_runner.compile_xmage_base(
            tmp_path / "jdk", "", "stamp", tmp_path / "base", log
        )
        raise AssertionError("the harness compiled")

    oracles = adapter.oracles
    export = SimpleNamespace(card="Trinket Mage", scenario="finds nothing")
    vars(export).update(
        method="m", unsupported=None, skipped=[], classify_failures=False
    )
    if failure is None:
        monkeypatch.setattr(oracle_runner.subprocess, "run", javac)
        monkeypatch.setattr(oracles, "check_xmage", check_xmage)
    else:
        key = (oracles.xmage_java.class_name("Trinket Mage") + "_m", "m")
        monkeypatch.setattr(oracle_runner, "write_xmage_tests", lambda *_: [key[0]])
        monkeypatch.setattr(oracle_runner, "run_xmage_tests", lambda *_: {key: failure})
        monkeypatch.setattr(oracles.xmage_java, "xmage_cards", lambda _: {"Island"})
        monkeypatch.setattr(oracles, "java_home", lambda: tmp_path)
    monkeypatch.setattr(adapter.oracles, "root", lambda: tmp_path)
    monkeypatch.setattr(adapter.oracles, "log_dir", lambda: tmp_path)
    monkeypatch.setattr(adapter.oracles, "checkout", lambda _oracle: tmp_path)
    monkeypatch.setattr(adapter.oracles, "locked", contextlib.nullcontext)
    monkeypatch.setattr(
        adapter.oracle_exports.Exports,
        "prepare",
        classmethod(
            lambda cls, entries, checkout, **kwargs: SimpleNamespace(
                xmage=[export], separate_classes=False
            )
        ),
    )
    monkeypatch.setattr(
        adapter.oracles, "check_forge", lambda *_: {"scenarios": [], "stale": []}
    )
    monkeypatch.setattr(adapter.oracles, "apply_gaps", lambda *_: [])
    results = tmp_path / "results.jsonl"
    adapter.run_checks(
        "oracle",
        [
            "oracle:Trinket+Mage/finds+nothing/xmage",
            "oracle:Trinket+Mage/finds+nothing/forge",
        ],
        tmp_path,
        results,
    )
    if not results.exists():
        return []
    return [json.loads(line) for line in results.read_text().splitlines()]


def test_a_harness_that_does_not_compile_fails_its_engines_checks(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    found = run_with_harness(monkeypatch, tmp_path, DUPLICATE_METHOD)
    assert [(r["check"], r["outcome"]) for r in found] == [
        ("oracle:Trinket+Mage/finds+nothing/xmage", "fail")
    ]
    assert "selectBlockers() is already defined" in found[0]["message"]


def test_a_machine_without_the_oracles_reports_nothing(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    assert run_with_harness(monkeypatch, tmp_path, None) == []


@pytest.mark.parametrize(
    ("failure", "outcomes"),
    [
        ("[TEST] Couldn't find a card: Island", []),
        ("Critical error, can't find card names in database.", []),
        ('because "this.expansionDao" is null', []),
        ("[TEST] Couldn't find a card: Islnad", ["fail"]),
    ],
)
def test_an_xmage_without_its_card_database_fails_no_scenario(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
    failure: str,
    outcomes: list[str],
) -> None:
    found = run_with_harness(monkeypatch, tmp_path, "", failure)
    assert [r["outcome"] for r in found if r["check"].endswith("xmage")] == outcomes
    if not outcomes:
        said = capsys.readouterr().err
        assert "could not load its card database" in said and failure in said


def test_the_runner_and_the_adapter_hash_a_side_the_same_way(tmp_path: Path) -> None:
    from vellum_tools import oracle_runner

    for name in adapter.ENGINE_SIDES["xmage"]:
        (tmp_path / name).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / name).write_text("class A {}")
    pin = next(o.commit for o in adapter.oracles.ORACLES if o.name == "xmage")
    assert adapter.side(tmp_path, "xmage") == oracle_runner.side_hash(
        tmp_path, "xmage", pin
    )


def test_repair_keeps_the_full_registry_until_the_paths_or_store_change(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from vellum_tools import card_files, card_store

    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    folder = tmp_path / "engine/cards/cards_1/set"
    folder.mkdir(parents=True)
    (folder / "alpha.rs").touch()
    (folder / "fire_ice.rs").touch()
    (tmp_path / "data").mkdir()

    def store(alpha: str) -> None:
        card_store.write(
            tmp_path / "data/card-store.tsv",
            [
                card_store.line("card", name, {"name": name, "first_set": "set"})
                for name in (alpha, "Fire // Ice", "Beta")
            ],
        )

    store("Alpha")
    files = adapter.card_paths(tmp_path)
    assert set(files) == {"Alpha", "Fire // Ice"}

    def unexpected(*args: object) -> None:
        pytest.fail("a repeated listing resolved a card name again")

    with monkeypatch.context() as patch:
        patch.setattr(card_files, "record_of", unexpected)
        (folder / "alpha.rs").write_text("// repaired")
        assert adapter.card_paths(tmp_path) == files
        assert adapter.group_names(tmp_path)["groups"] == [
            "Alpha",
            "Fire",
            "Fire+%2F%2F+Ice",
            "Generated",
        ]

    (folder / "fire_ice.rs").unlink()
    (folder / "beta.rs").touch()
    assert set(adapter.card_paths(tmp_path)) == {"Alpha", "Beta"}
    store("Álpha")
    assert set(adapter.card_paths(tmp_path)) == {"Álpha", "Beta"}


def test_gate_cards_handles_aliases_engines_overrides_and_ambiguity(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from vellum_tools.ignite import stage_history

    files = {
        "Fire // Ice": "engine/cards/c/abc/fire_ice.rs",
        "Trinket Mage": "engine/cards/c/abc/trinket_mage.rs",
    }
    history = stage_history.History(
        paths=frozenset(
            {"engine/cards/c/abc/fire_ice.rs", "engine/cards/c/abc/missing.rs"}
        ),
        required=frozenset(
            {
                "oracle:Trinket+Mage/finds+nothing/xmage",
                "oracle:Generated/Generated+7/forge",
                "oracle-nightly:Other/scen/forge",
                "rust:unrelated",
            }
        ),
        supplied_paths=True,
    )
    assert adapter.gate_cards("oracle", history, history.paths, files) == [
        "Fire // Ice",
        "Generated",
        "Trinket Mage",
    ]
    for ambiguous in (
        "oracle:malformed",
        "oracle:Trinket+Mage/finds+nothing/unknown",
        "oracle:Trinket%20Mage/finds+nothing/forge",
    ):
        bad = stage_history.History(
            paths=history.paths, required=frozenset({ambiguous}), supplied_paths=True
        )
        assert adapter.gate_cards("oracle", bad, bad.paths, files) is None

    monkeypatch.delenv("IGNITE_GATE_PATHS", raising=False)
    with pytest.raises(ValueError):
        adapter.gate_paths(stage_history.History(supplied_paths=False))
    monkeypatch.setenv(
        "IGNITE_GATE_PATHS", json.dumps(["engine/cards/c/abc/trinket_mage.rs"])
    )
    assert adapter.gate_paths(stage_history.History(supplied_paths=False)) == frozenset(
        {"engine/cards/c/abc/trinket_mage.rs"}
    )


@pytest.mark.parametrize("end", [b"", b"# 3 false\n", b"# 1 false", b"# 1 false\n{}\n"])
def test_nightly_rejects_truncated_or_extra_rows(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, end: bytes
) -> None:
    repo = repo_with_lists(tmp_path, [])
    fake_listing(monkeypatch, tmp_path)
    row = json.dumps(ENTRIES[0]).encode() + b"\n"
    monkeypatch.setattr(
        adapter, "dump_lines", lambda *a, **kw: [row, *end.splitlines(True)]
    )
    monkeypatch.setattr(
        adapter, "exported", lambda *a, **kw: {"Trinket Mage / finds an artifact": "x"}
    )
    for _ in range(2):
        with pytest.raises(ValueError, match="dump"):
            adapter.list_checks("oracle-nightly", repo, "nightly")


@pytest.mark.parametrize(
    ("engine", "kind", "message"),
    [
        ("xmage", "script", "[TEST] Couldn't find a card: Culling Drone"),
        (
            "xmage",
            "script",
            "Missing TARGET def for turn 1, step PRECOMBAT_MAIN, PlayerA",
        ),
        (
            "xmage",
            "script",
            "Missing CHOICE def for turn 1, step DECLARE_ATTACKERS, PlayerB",
        ),
        (
            "xmage",
            "script",
            "Missing DIE ROLL RESULT def for turn 1, step PRECOMBAT_MAIN, PlayerA",
        ),
        ("xmage", "script", "Can't find ability to activate command: Cast Sinkhole"),
        (
            "xmage",
            "script",
            "Found wrong choice command (invalid target or miss skip command):",
        ),
        ("xmage", "script", "Player PlayerA must have 0 actions but found 91"),
        (
            "xmage",
            "script",
            "no untapped Zookeeper Mechan of PlayerA has {T}: Add {R}; XMage has: untapped []",
        ),
        (
            "xmage",
            "script",
            "(Targets of PlayerA) Count are not equal (found [Turntimber Ranger]). "
            "Make sure you use target.chooseXXX instead player.choose. Also some inner choose "
            "dialogs can be set up only in strict mode. expected:<0> but was:<1>",
        ),
        (
            "xmage",
            "disagreement",
            "Life amounts are not equal for player PlayerA expected:<21> but was:<20>",
        ),
        (
            "xmage",
            "disagreement",
            "tapped mana sources of PlayerA expected:<3> but was:<5>",
        ),
        ("xmage", "disagreement", "power of Khenra Scrapper expected:<2> but was:<3>"),
        (
            "xmage",
            "disagreement",
            "PlayerA mana pool: colorless expected:<0> but was:<1>",
        ),
        ("forge", "script", "Forge offers no land play for Izzet Guildgate (3)"),
        ("forge", "script", "Forge could not tap Zookeeper Mechan (2) for mana"),
        ("forge", "script", 'no {"pick":"Card","card":"Maraleaf Pixie"} among []'),
        (
            "forge",
            "script",
            'the game ended before step 4: {"op":"answer","player":1,"kind":"YesNo",'
            '"purpose":"may","pick":{"pick":"Yes"}}',
        ),
        (
            "forge",
            "script",
            'Vellum answered a "improvise" choice for p0 that Forge never asked for; '
            "the harness may not handle this purpose",
        ),
        (
            "forge",
            "disagreement",
            'step 31 {"assert":"Tapped","player":0,"card":"Multiversal Passage","count":1}: '
            "Forge has 0 at turn 3 COMBAT_END, stack 0",
        ),
        (
            "forge",
            "disagreement",
            'step 7 {"assert":"Count","player":0,"zone":"Graveyard","card":null,"count":1}: '
            "Forge has 2 at turn 3 MAIN1, stack 0",
        ),
    ],
)
def test_exploration_classifies_reported_messages(
    monkeypatch: pytest.MonkeyPatch,
    engine: str,
    kind: str,
    message: str,
) -> None:
    """Historical exploration reports include script faults with assertion-like wording."""
    from vellum_tools.ignite import oracle_findings

    check = f"oracle-generated:41/{engine}"
    entry = scenario("Generated 41", card="Generated")
    other = "Forge" if engine == "xmage" else "XMage"
    prefix = f"disagreement, {other} has no verdict" if kind == "disagreement" else kind
    monkeypatch.setattr(adapter.oracles, "apply_gaps", lambda *_: [])
    reports: dict[str, object] = {
        "scenarios": [{**entry, "status": "fail", "failure": message}]
    }
    found = adapter.report(
        "oracle-generated", engine, reports, {"Generated / Generated 41": {engine}}
    )
    assert oracle_findings.finish([check], found, {"oracle-generated:41": entry}) == [
        {"check": check, "outcome": "fail", "message": f"[{prefix}] {message}"}
    ]


def test_exploration_reports_the_first_fault_and_the_other_oracles_verdict(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
) -> None:
    from vellum_tools.oracle_exports import Exports

    family: str = "oracle-generated"
    script = {
        41: 'p0 has no Izzet Guildgate at step 2 for "play land" (seed 41)',
        44: 'p1 has no Maraleaf Pixie at step 17 for "cast spell" (seed 44)',
        47: 'p0 has no Plague Myr at step 3 for "'
        + "activate ability " * 30
        + '" (seed 47)',
    }
    cards = {41: "Izzet Guildgate", 44: "Maraleaf Pixie", 47: "Plague Myr"}
    entries: dict[int, dict[str, object]] = {
        seed: scenario(
            f"Generated {seed}",
            card="Generated",
            setup={"players": [{"hand": [cards[seed]]}] if seed in cards else []},
        )
        for seed in (41, 44, 47, 50, 53, 56, 59, 62)
    }

    def check(seed: int, engine: str) -> str:
        return f"{family}:{seed}/{engine}"

    names = [
        check(44, "forge"),
        check(47, "forge"),
        check(41, "forge"),
        check(50, "xmage"),
        check(50, "forge"),
        check(53, "xmage"),
        check(53, "forge"),
        check(56, "xmage"),
        check(59, "forge"),
        check(62, "forge"),
    ]
    wanted: dict[str, set[str]] = {}
    for name in names:
        card, title, engine = adapter.parse_name(name)
        wanted.setdefault(f"{card} / {title}", set()).add(engine)
    monkeypatch.setattr(
        oracle_seeds, "selected", lambda *_: (list(entries.values()), wanted, [])
    )
    monkeypatch.setattr(oracle_seeds, "lanes", lambda: 2)
    oracles = adapter.oracles
    monkeypatch.setattr(oracles, "require_built", lambda: None)
    monkeypatch.setattr(oracles, "root", lambda: tmp_path)
    monkeypatch.setattr(oracles, "log_dir", lambda: tmp_path)
    monkeypatch.setattr(oracles, "locked", contextlib.nullcontext)
    monkeypatch.setattr(oracles, "apply_gaps", lambda *_: [])
    monkeypatch.setattr(
        adapter.oracle_prepared, "prepare", lambda *_, **__: Exports([], [], [])
    )

    def failure(seed: int, kind: str, *messages: str) -> dict[str, object]:
        return {
            **entries[seed],
            "status": "fail",
            "failure_kind": kind,
            "failures": list(messages),
        }

    xmage: list[dict[str, object]] = [
        failure(seed, "disagreement", f"life {seed}, expected 20")
        for seed in (50, 53, 56)
    ]
    forge: list[dict[str, object]] = [
        *(
            failure(seed, "script", text, 'step 9 {"assert":"Life"}: Forge has 18')
            for seed, text in script.items()
        ),
        {**entries[50], "status": "pass", "failures": []},
        failure(
            53, "disagreement", "final state of p0 life: Vellum has 20, Forge has 18"
        ),
        failure(59, "crash", "Forge threw java.lang.NullPointerException"),
        failure(62, "crash", "Forge threw java.lang.NullPointerException"),
    ]
    monkeypatch.setattr(oracles, "check_xmage", lambda *_: {"scenarios": xmage})
    monkeypatch.setattr(oracles, "check_forge", lambda *_: {"scenarios": forge})

    results = tmp_path / "results.jsonl"
    adapter.run_checks(family, names, tmp_path, results)
    found = {
        row["check"]: row for row in map(json.loads, results.read_text().splitlines())
    }
    assert set(found) == set(names)
    assert found[check(44, "forge")]["message"] == f"[script] {script[44]}"
    assert found[check(44, "forge")]["outcome"] == "fail"
    for seed in (41, 47):
        assert found[check(seed, "forge")] == {
            "check": check(seed, "forge"),
            "outcome": "pass",
            "message": f"unsupported: same script fault as {check(44, 'forge')}",
        }
    for seed, comparison in (
        (50, "agrees with Vellum"),
        (53, "disagrees too"),
        (56, "has no verdict"),
    ):
        assert found[check(seed, "xmage")]["outcome"] == "fail"
        assert found[check(seed, "xmage")]["message"] == (
            f"[disagreement, Forge {comparison}] life {seed}, expected 20"
        )
    assert found[check(53, "forge")]["message"].startswith(
        "[disagreement, XMage disagrees too]"
    )
    for seed in (59, 62):
        assert found[check(seed, "forge")]["outcome"] == "fail"
        assert (
            found[check(seed, "forge")]["message"]
            == "[crash] Forge threw java.lang.NullPointerException"
        )


def test_a_vellum_panic_is_an_exploration_crash(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
) -> None:
    monkeypatch.setattr(adapter.oracles, "require_built", lambda: None)
    monkeypatch.setattr(
        oracle_seeds,
        "dump_seeds",
        lambda *_: (
            [],
            [({"card": "Generated", "name": "Generated 41"}, "Vellum panicked")],
        ),
    )
    results = tmp_path / "results.jsonl"
    check = "oracle-generated:41/xmage"
    adapter.run_checks("oracle-generated", [check], tmp_path, results)
    assert json.loads(results.read_text()) == {
        "check": check,
        "outcome": "fail",
        "message": "[crash] Vellum panicked",
    }
