import argparse
import json
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
from collections.abc import Callable
from pathlib import Path

import pytest

from vellum_tools import (
    deps,
    oracle_batch,
    oracle_exports,
    oracle_pack,
    oracle_runner,
    oracles,
    xmage_java,
)


def git(cwd: Path, *args: str) -> str:
    return subprocess.run(
        ["git", *args], cwd=cwd, capture_output=True, text=True, check=True
    ).stdout.strip()


def upstream(path: Path) -> str:
    """A repository with two commits; returns the first, which the oracle pins."""
    path.mkdir()
    git(path, "init", "--quiet")
    for text in ("pinned", "newer"):
        (path / "README").write_text(text)
        git(path, "add", "README")
        git(path, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", text)
    return git(path, "rev-parse", "HEAD~1")


def test_setup_fetches_and_builds_once(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    pinned = upstream(tmp_path / "upstream")
    # The build stands in for Maven: it counts its runs in the checkout.
    oracle = oracles.Oracle(
        name="fake",
        repo=(tmp_path / "upstream").as_uri(),
        commit=pinned,
        build=(sys.executable, "-c", "open('builds', 'a').write('built\\n')"),
    )
    monkeypatch.setattr(oracles, "ORACLES", (oracle,))
    monkeypatch.setattr(oracles, "mvn", lambda *args: list(args))
    # Installing the formulas (Homebrew, Windows downloads) is not what the test covers, and
    # Linux has no formulas to install.
    monkeypatch.setattr(oracles, "ensure_formulas", lambda log: [])
    monkeypatch.setattr(oracles, "brew_prefix", lambda formula: tmp_path / formula)
    monkeypatch.setattr(oracles, "windows_jdk", lambda: tmp_path / "jdk")
    monkeypatch.setattr(oracles, "windows_maven", lambda: tmp_path)
    monkeypatch.setattr(oracles, "configure_forge", lambda: None)

    def summary() -> dict[str, object]:
        assert oracles.setup(argparse.Namespace()) == 0
        return json.loads(capsys.readouterr().out)["fake"]

    first = summary()
    assert (first["fetched"], first["built"]) == (True, True)
    checkout = oracles.checkout(oracle)
    assert git(checkout, "rev-parse", "HEAD") == pinned
    assert (checkout / "README").read_text() == "pinned"

    second = summary()
    assert (second["fetched"], second["built"]) == (False, False)
    assert (checkout / "builds").read_text() == "built\n"


def test_card_classpath_miss_uses_cloud_maven_egress(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    monkeypatch.setenv("VELLUM_CODEX_MAVEN_TRUST_STORE", str(tmp_path / "cacerts"))
    (tmp_path / "cacerts").touch()
    monkeypatch.setenv(
        "https_proxy", "http://worker:fixture%26secret@proxy.example:8080"
    )
    monkeypatch.setenv("no_proxy", ".local.example")
    monkeypatch.setenv("JDK_JAVA_OPTIONS", "-XX:+UseSerialGC")
    for name in ("JAVA_TOOL_OPTIONS", "MAVEN_ARGS", "MAVEN_OPTS", "_JAVA_OPTIONS"):
        monkeypatch.delenv(name, raising=False)
    monkeypatch.setattr(Path, "home", lambda: tmp_path)
    monkeypatch.setattr(oracle_runner.shutil, "which", lambda _: None)

    settings = tmp_path / "original-home" / ".m2" / "settings.xml"
    settings.parent.mkdir(parents=True)
    monkeypatch.setenv("VELLUM_CODEX_MAVEN_USER_SETTINGS", str(settings))
    original = (
        '<settings xmlns="http://maven.apache.org/SETTINGS/1.2.0">'
        "<mirrors><mirror><id>existing</id></mirror></mirrors></settings>"
    )
    settings.write_text(original)
    seen_settings: list[Path] = []

    def resolve(
        argv: list[str], *, env: dict[str, str], **kwargs: object
    ) -> subprocess.CompletedProcess[str]:
        assert argv[0] == "mvn"
        assert f"{oracle_pack.DEPENDENCY_PLUGIN}:build-classpath" in argv
        assert kwargs["cwd"] == tmp_path
        path = Path(argv[argv.index("--settings") + 1])
        seen_settings.append(path)
        config = ET.parse(path).getroot()
        assert config.findtext("{*}mirrors/{*}mirror/{*}id") == "existing"
        proxy = config.find("{*}proxies/{*}proxy")
        assert proxy is not None
        assert proxy.findtext("{*}host") == "proxy.example"
        assert proxy.findtext("{*}port") == "8080"
        assert proxy.findtext("{*}nonProxyHosts") == "local.example|*.local.example"
        assert proxy.findtext("{*}password") == "${env.VELLUM_MAVEN_PROXY_PASSWORD}"
        assert env["VELLUM_MAVEN_PROXY_PASSWORD"] == "fixture&secret"
        assert env["JDK_JAVA_OPTIONS"] == (
            f'-XX:+UseSerialGC -Djavax.net.ssl.trustStore="{tmp_path / "cacerts"}"'
        )
        assert "fixture&secret" not in path.read_text()
        output = next(
            arg.split("=", 1)[1] for arg in argv if arg.startswith("-Dmdep.outputFile=")
        )
        Path(output).write_text(str(jar))
        return subprocess.CompletedProcess(argv, 0)

    # Every path of the classpath exists, so the second call reuses the cached one:
    # `xmage_classpath` resolves it again only when one of its paths has gone.
    jar: Path = tmp_path / "resolved.jar"
    jar.touch()
    for classes in ("test-classes", "classes"):
        (tmp_path / "Mage.Tests" / "target" / classes).mkdir(parents=True)
    monkeypatch.setattr(oracle_runner.subprocess, "run", resolve)
    log = tmp_path / "oracle.log"
    cp = oracle_runner.xmage_classpath(
        tmp_path, "pin", tmp_path, oracles.mvn, tmp_path, log
    )
    assert cp.endswith("resolved.jar")
    assert settings.read_text() == original
    assert len(seen_settings) == 1 and not seen_settings[0].exists()
    assert "fixture" not in log.read_text()

    # A cache directory that moved keeps its files but not the paths they name.
    moved = tmp_path / "moved"
    moved.mkdir()
    for name in ("xmage-test.cp", "xmage-test.cp.stamp"):
        (moved / name).write_bytes((tmp_path / name).read_bytes())
    oracle_runner.xmage_classpath(tmp_path, "pin", moved, oracles.mvn, tmp_path, log)
    assert len(seen_settings) == 2

    monkeypatch.delenv("https_proxy")
    assert (
        oracle_runner.xmage_classpath(
            tmp_path, "pin", tmp_path, oracles.mvn, tmp_path, log
        )
        == cp
    )
    assert len(seen_settings) == 2


def test_xmage_classpath_reinstalls_missing_local_mage_artifacts(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    monkeypatch.setattr(oracle_runner.shutil, "which", lambda _: None)
    marker: Path = (
        tmp_path / "m2" / "org" / "mage" / "mage" / "1.4.63" / "mage.lastUpdated"
    )
    marker.parent.mkdir(parents=True)
    marker.write_text("cached failure")
    jar: Path = tmp_path / "resolved.jar"
    jar.touch()
    calls: list[list[str]] = []

    def fake_run(
        argv: list[str], *, stdout: object, **kwargs: object
    ) -> subprocess.CompletedProcess[bytes]:
        calls.append(argv)
        if f"{oracle_pack.DEPENDENCY_PLUGIN}:build-classpath" in argv:
            if len(calls) == 1:
                stdout.write(  # type: ignore[union-attr]
                    "[ERROR] Could not resolve dependencies for project org.mage:mage-tests\n"
                )
                return subprocess.CompletedProcess(argv, 1)
            output = next(
                arg.split("=", 1)[1]
                for arg in argv
                if arg.startswith("-Dmdep.outputFile=")
            )
            Path(output).write_text(str(jar))
            return subprocess.CompletedProcess(argv, 0)
        assert list(oracle_runner.XMAGE_INSTALL_ARGS) == [
            a for a in oracle_runner.XMAGE_INSTALL_ARGS if a in argv
        ]
        assert not marker.exists()
        return subprocess.CompletedProcess(argv, 0)

    monkeypatch.setattr(oracle_runner.subprocess, "run", fake_run)
    log = tmp_path / "oracle.log"
    cp = oracle_runner.xmage_classpath(
        tmp_path, "pin", tmp_path, oracles.mvn, tmp_path, log
    )
    assert cp.endswith("resolved.jar")
    assert len(calls) == 3
    assert "install" in calls[1]


def test_exporter_gaps_turn_failures_unsupported_and_report_stale_ones(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(
        oracles,
        "EXPORTER_GAPS",
        {
            ("xmage", "Generated", "Generated 1"): {"gap": "a gap", "failure": "x"},
            ("xmage", "Generated", "Generated 2"): {"gap": "another gap"},
            ("xmage", "Generated", "Generated 3"): {"gap": "an exporter refusal"},
            ("xmage", "Generated", "Generated 4"): {"gap": "a gap", "failure": "x"},
            ("forge", "Generated", "Generated 1"): {"gap": "Forge's gap"},
        },
    )
    result: dict[str, object] = {
        "pass": 1,
        "fail": 2,
        "allowlisted": 0,
        "unsupported": 1,
        "scenarios": [
            {
                "card": "Generated",
                "name": "Generated 1",
                "status": "fail",
                "failure": "x",
            },
            {"card": "Generated", "name": "Generated 2", "status": "pass"},
            {
                "card": "Generated",
                "name": "Generated 3",
                "status": "unsupported",
                "reason": "an exporter refusal",
            },
            {
                "card": "Generated",
                "name": "Generated 4",
                "status": "fail",
                "failure": "life 20, expected 18",
            },
        ],
    }
    # Generated 2 passes, so its entry is stale; Forge's entry is not XMage's.
    assert oracles.apply_gaps("xmage", result) == ["Generated / Generated 2"]
    assert result["fail"] == 1 and result["unsupported"] == 2 and result["pass"] == 1
    gap = result["scenarios"][0]  # pyre-ignore[16]
    assert gap["status"] == "unsupported" and gap["reason"] == "exporter gap: a gap"
    assert "failure" not in gap
    regression = result["scenarios"][3]
    assert regression["status"] == "fail"
    assert regression["failure"] == "life 20, expected 18"


def test_generated_scenarios_are_marked() -> None:
    result: dict[str, object] = {
        "scenarios": [
            {"card": "Oust", "name": "generated 1: cast from hand", "status": "pass"},
            {"card": "Oust", "name": "Oust exiles", "status": "pass"},
        ]
    }
    oracles.mark_generated(result)
    marked = [s.get("generated", False) for s in result["scenarios"]]  # pyre-ignore[16]
    assert marked == [True, False]


SCENARIOS: list[dict[str, object]] = [
    {"card": "Bonecrusher Giant", "name": "casts both faces"},
    {"card": "Counterspell", "name": "counters a spell"},
    {"card": "Ponder", "name": "looks at three"},
]


def fake_oracles(monkeypatch: pytest.MonkeyPatch) -> list[list[str]]:
    """Replaces the dump and both oracles with stand-ins that pass every scenario; returns the
    cards each oracle played, then "sim" for each round of Forge's AI games."""
    played: list[list[str]] = []
    monkeypatch.setenv("VELLUM_CACHE", tempfile.mkdtemp(prefix="vellum-oracle-test-"))

    def check(exports: oracle_exports.Exports, _work: Path) -> dict[str, object]:
        played.append([str(e["card"]) for e in exports.forge])
        scenarios = [{**e, "status": "pass"} for e in exports.forge]
        return {"pass": len(scenarios), "fail": 0, "scenarios": scenarios}

    monkeypatch.setattr(
        oracles, "dump_scenarios", lambda path, log, cards=(): SCENARIOS
    )

    def prepare(
        entries: list[dict[str, object]], checkout: Path
    ) -> oracle_exports.Exports:
        java = [
            xmage_java.Export(str(e["card"]), str(e["name"]), f"s{i}")
            for i, e in enumerate(entries)
        ]
        return oracle_exports.Exports(java, entries, [])

    monkeypatch.setattr(oracle_exports.Exports, "prepare", prepare)
    monkeypatch.setattr(oracles, "require_built", lambda: None)
    monkeypatch.setattr(oracles, "check_xmage", check)
    monkeypatch.setattr(oracles, "check_forge", check)

    def sim(_log: Path, _games: int) -> list[str]:
        played.append(["sim"])
        return []

    monkeypatch.setattr(oracles, "sim_forge", sim)
    return played


def oracle_args(
    *cards: str,
    no_sim: bool = False,
    lock_wait: float | None = None,
) -> argparse.Namespace:
    return argparse.Namespace(cards=list(cards), no_sim=no_sim, lock_wait=lock_wait)


def test_no_sim_skips_forge_s_games_and_cards_narrow_the_scenarios(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    played = fake_oracles(monkeypatch)
    assert oracles.oracle(oracle_args("Ponder", no_sim=True)) == 0
    assert played == [["Ponder"], ["Ponder"]]
    played.clear()
    assert oracles.oracle(oracle_args()) == 0
    assert played == [["Bonecrusher Giant", "Counterspell", "Ponder"]] * 2 + [["sim"]]


def test_an_adventure_cards_full_name_selects_its_scenarios(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    played = fake_oracles(monkeypatch)
    assert oracles.oracle(oracle_args("Bonecrusher Giant // Stomp", no_sim=True)) == 0
    assert played == [["Bonecrusher Giant"], ["Bonecrusher Giant"]]


def test_a_double_faced_store_name_selects_the_front_faces_scenarios(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    played = fake_oracles(monkeypatch)
    monkeypatch.setattr(
        oracles,
        "dump_scenarios",
        lambda path, log, cards: [
            *SCENARIOS,
            {"card": "Jace, Vryn's Prodigy", "name": "returns transformed"},
        ],
    )
    assert (
        oracles.oracle(
            oracle_args("Jace, Vryn's Prodigy // Jace, Telepath Unbound", no_sim=True)
        )
        == 0
    )
    assert played == [["Jace, Vryn's Prodigy"]] * 2


def test_a_run_waiting_past_the_lock_wait_cannot_run(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    played = fake_oracles(monkeypatch)
    with oracles.locked():
        code = oracles.oracle(oracle_args("Ponder", lock_wait=0.2))
    assert code == deps.CANNOT_RUN
    assert played == []


def test_compiled_exports_of_earlier_runs_are_deleted_before_xmage_runs(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    stale = oracles.compiled_tests() / "GoneCardVellumTest.class"
    stale.parent.mkdir(parents=True)
    stale.write_bytes(b"")
    oracles.clear_compiled_tests()
    assert not stale.exists()


def test_the_class_data_archive_is_named_by_engine_and_side(tmp_path: Path) -> None:
    archive = oracle_runner.cds_archive(tmp_path, "forge", "abc")
    assert archive == tmp_path / "cds" / "forge-abc.jsa"
    flags = oracle_runner.cds_flags(archive)
    assert flags == (
        "-XX:+AutoCreateSharedArchive",
        f"-XX:SharedArchiveFile={archive}",
    )
    assert archive.parent.is_dir()
    assert not any("Share" in flag for flag in oracle_runner.JVM_FLAGS)


def test_a_compiled_class_is_keyed_by_its_source_and_the_xmage_side(
    tmp_path: Path,
) -> None:
    source = tmp_path / "AVellumTest.java"
    source.write_text("class A {}")
    key = oracle_runner.class_cache_key(source, "side-1")
    assert key == oracle_runner.class_cache_key(source, "side-1")
    assert key != oracle_runner.class_cache_key(source, "side-2")
    source.write_text("class A { int x; }")
    assert key != oracle_runner.class_cache_key(source, "side-1")


def test_a_cached_class_is_not_compiled_again(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = tmp_path / "root"
    src = tmp_path / "src"
    src.mkdir()
    (src / "AVellumTest.java").write_text("class A {}")
    (src / xmage_java.BASE.name).write_text("class Base {}")
    monkeypatch.setattr(oracle_runner, "xmage_classpath", lambda *a: "cp")
    monkeypatch.setattr(oracle_runner, "compile_xmage_base", lambda *a: None)
    (root / "xmage-base").mkdir(parents=True)
    compiled: list[list[Path]] = []

    def compile_classes(
        _home: Path,
        _cp: str,
        sources: list[Path],
        cache: Path,
        keys: dict[Path, str],
        _log: Path,
    ) -> bool:
        compiled.append(list(sources))
        for source in sources:
            (cache / keys[source]).mkdir()
        return True

    monkeypatch.setattr(oracle_runner, "_compile_missing_classes", compile_classes)
    monkeypatch.setattr(oracle_runner.subprocess, "run", lambda *a, **k: None)
    for _ in range(2):
        oracle_runner.run_xmage_tests(
            tmp_path,
            tmp_path,
            "pin",
            root,
            oracles.mvn,
            src,
            ["A"],
            tmp_path / "log",
            "s",
        )
    assert [[p.name for p in c] for c in compiled] == [["AVellumTest.java"]]
    (src / "AVellumTest.java").write_text("class A { int x; }")
    oracle_runner.run_xmage_tests(
        tmp_path, tmp_path, "pin", root, oracles.mvn, src, ["A"], tmp_path / "log", "s"
    )
    assert len(compiled) == 2


def test_playback_runs_in_bounded_batches_keeping_each_cards_scenarios_together(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    played = fake_oracles(monkeypatch)
    monkeypatch.setattr(oracle_batch, "PLAYBACK_BATCH", 2)
    monkeypatch.setattr(
        oracles,
        "dump_scenarios",
        lambda path, log, cards: [
            *SCENARIOS,
            {"card": "Counterspell", "name": "counters an ability"},
        ],
    )
    cards = ("Bonecrusher Giant", "Counterspell", "Ponder")
    assert oracles.oracle(oracle_args(*cards, no_sim=True)) == 0
    two = ["Bonecrusher Giant", "Counterspell", "Counterspell"]
    assert played == [two, two, ["Ponder"], ["Ponder"]]
    summary = json.loads(capsys.readouterr().out)
    assert summary["crashed"] == []
    full = json.loads(Path(summary["report"]).read_text())
    assert full["xmage"]["pass"] == 4
    assert [s["card"] for s in full["forge"]["scenarios"]] == [*two, "Ponder"]


def test_a_dump_error_that_is_not_a_panic_fails_the_run_before_any_playback(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    played = fake_oracles(monkeypatch)
    dumps: list[list[str]] = []

    def dump(_path: Path, _log: Path, cards: list[str]) -> list[dict[str, object]]:
        dumps.append(cards)
        if "Ponder" in cards:
            raise oracles.StepFailed("cargo build failed\nerror: linker failed")
        return SCENARIOS

    monkeypatch.setattr(oracles, "dump_scenarios", dump)
    code = oracles.oracle(oracle_args("Counterspell", "Ponder", no_sim=True))
    assert code == deps.CANNOT_RUN
    assert (dumps, played) == ([["Counterspell", "Ponder"]], [])
    assert capsys.readouterr().out == ""


def test_a_card_whose_dump_panics_is_reported_and_alone_writes_no_report(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    played = fake_oracles(monkeypatch)
    said: str = "thread 'main' panicked at derive/mod.rs:1:1:\nno cost"

    def dump(_path: Path, _log: Path, cards: list[str]) -> list[dict[str, object]]:
        if "Ponder" in cards:
            raise oracles.StepFailed(f"dump failed\n{said}\nnote: backtrace")
        return SCENARIOS

    monkeypatch.setattr(oracles, "dump_scenarios", dump)
    # Beside a card that plays, the panicking card is listed, and the run fails.
    assert oracles.oracle(oracle_args("Counterspell", "Ponder", no_sim=True)) == 1
    assert played == [["Counterspell"], ["Counterspell"]]
    summary = json.loads(capsys.readouterr().out)
    assert summary["crashed"] == [{"card": "Ponder", "error": said}]
    # Alone, it writes no report and says its panic, as before.
    played.clear()
    assert oracles.oracle(oracle_args("Ponder", no_sim=True)) == deps.CANNOT_RUN
    out = capsys.readouterr()
    assert (played, out.out) == ([], "")
    assert said in out.err


def test_an_engine_that_fails_writes_no_report(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    fake_oracles(monkeypatch)

    def broken(_exports: oracle_exports.Exports, _log: Path) -> dict[str, object]:
        raise oracles.StepFailed("XMage ran no Vellum tests")

    monkeypatch.setattr(oracles, "check_xmage", broken)
    assert oracles.oracle(oracle_args("Ponder", no_sim=True)) == 1
    assert capsys.readouterr().out == ""
