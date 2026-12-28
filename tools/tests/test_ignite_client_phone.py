"""The phone clippy family: how Cargo's JSON stream for one target becomes the target's result,
and that a machine without the Android NDK or a phone's Rust target reports the check as
`cannot-run`."""

from __future__ import annotations

import json
import subprocess
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest

from vellum_tools import android_sdk
from vellum_tools.client import paths as client_paths
from vellum_tools.ignite import RESULTS_ENV, Result
from vellum_tools.ignite import client_phone

IOS: client_phone.Phone = client_phone.PHONES[0]
ANDROID: client_phone.Phone = client_phone.PHONES[1]
FINISHED: str = json.dumps({"reason": "build-finished", "success": True})


_REAL_HAS_STD: Callable[[str], bool] = client_phone.has_std


@pytest.fixture(autouse=True)
def installed_targets(monkeypatch: pytest.MonkeyPatch) -> None:
    """Gives every test both phone targets, whatever this machine has installed."""
    monkeypatch.setattr(client_phone, "has_std", lambda _target: True)


def warning(file: str, line: int, text: str) -> str:
    span = {"file_name": file, "line_start": line, "is_primary": True}
    body = {"level": "warning", "rendered": text, "spans": [span]}
    return json.dumps({"reason": "compiler-message", "message": body})


def test_phone_clippy_keeps_its_own_build_directory() -> None:
    for phone in (IOS, ANDROID):
        command = client_phone.command(phone)
        target = command[command.index("--target-dir") + 1]
        assert f'build.build-dir="{Path(target).as_posix()}"' in command


def test_a_clean_build_passes() -> None:
    assert client_phone.results(IOS, FINISHED, 0, "") == Result(IOS.check, "pass")


def test_a_warning_fails_at_the_first_place_in_the_repository() -> None:
    output = "\n".join(
        [
            warning(
                "/rustup/lib/rustlib/src/rust/library/std/src/thread/local.rs", 286, "a"
            ),
            warning(
                "client/crates/vellum_client/src/ffi/services.rs", 9, "unused import"
            ),
            FINISHED,
        ]
    )
    result = client_phone.results(IOS, output, 0, "")
    assert result.outcome == "fail"
    assert result.at == "client/crates/vellum_client/src/ffi/services.rs:9"
    assert "unused import" in result.message


def test_a_failed_build_script_fails_with_its_output() -> None:
    result = client_phone.results(ANDROID, "", 101, "error: failed to run custom build")
    assert result.outcome == "fail"
    assert "failed to run custom build" in result.message


def test_without_the_ndk_the_android_check_cannot_run(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(android_sdk, "ndk_tools", lambda: tmp_path / "missing")
    monkeypatch.setenv(RESULTS_ENV, str(tmp_path / "results.jsonl"))
    assert client_phone.main(["client-phone-clippy", "run", ANDROID.check]) == 0
    line = json.loads((tmp_path / "results.jsonl").read_text())
    assert (line["check"], line["outcome"], line["reason"]) == (
        ANDROID.check,
        "incomplete",
        "cannot-run",
    )


def test_without_its_rust_target_a_phone_check_cannot_run(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(client_phone, "has_std", _REAL_HAS_STD)
    monkeypatch.setattr(client_paths, "WORKSPACE", tmp_path)
    monkeypatch.setenv(RESULTS_ENV, str(tmp_path / "results.jsonl"))

    def rustc(cmd: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        assert cmd[0] == "rustc", "clippy must not start without the target"
        return subprocess.CompletedProcess(cmd, 0, stdout=f"{tmp_path}/missing\n")

    monkeypatch.setattr(client_phone.subprocess, "run", rustc)
    assert client_phone.main([client_phone.FAMILY, "run", IOS.check]) == 0
    line = json.loads((tmp_path / "results.jsonl").read_text())
    assert (line["outcome"], line["reason"]) == ("incomplete", "cannot-run")
    assert IOS.target in line["message"]


def test_phone_clippy_inputs_leave_out_files_the_library_never_reads() -> None:
    """Every input is a file that a phone build of `vellum_client` reads, so an edit to a file
    that only tests or `vellum_inspect` read keeps the cached verdicts."""
    import tomllib

    from vellum_tools import paths

    text = (paths.REPO / "ignite/checks/client.toml").read_text(encoding="utf-8")
    family = tomllib.loads(text)["family"][client_phone.FAMILY]
    inputs = set(family["inputs"])
    assert "crate-lib:vellum_client" in inputs
    for unread in (
        "data/client/conventions/**",
        "data/client/corpus.txt",
        "docs/sample-decks/**",
    ):
        assert unread not in inputs
    # The card crates' build scripts generate code from these, so clippy reads them.
    assert {"data/card-store.tsv", "data/catalogs.json"} <= inputs


def test_build_compiles_each_phone_it_can_and_never_fails(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The product build only warms the target directory: the check reports clippy's verdict."""
    monkeypatch.setattr(client_paths, "WORKSPACE", tmp_path / "client")
    monkeypatch.setattr(android_sdk, "ndk_tools", lambda: Path("/nonexistent"))
    ran = _fake_cargo(monkeypatch, FINISHED)
    assert client_phone.main([client_phone.FAMILY, "build"]) == 0
    assert [c[c.index("--target") + 1] for c in ran] == [IOS.target]


def _init_repo(root: Path) -> Path:
    workspace = root / "client"
    workspace.mkdir(parents=True)
    (workspace / "lib.rs").write_text("pub fn ok() {}\n", encoding="utf-8")
    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
    subprocess.run(
        ["git", "config", "user.email", "test@example.com"], cwd=root, check=True
    )
    subprocess.run(["git", "config", "user.name", "Test"], cwd=root, check=True)
    subprocess.run(["git", "add", "client/lib.rs"], cwd=root, check=True)
    subprocess.run(["git", "commit", "-q", "-m", "init"], cwd=root, check=True)
    return workspace


_REAL_RUN: Callable[..., subprocess.CompletedProcess[Any]] = subprocess.run


def _fake_cargo(
    monkeypatch: pytest.MonkeyPatch,
    stdout: str,
    returncode: int = 0,
    stderr: str = "",
) -> list[list[str]]:
    cargo_calls: list[list[str]] = []

    def fake_run(cmd: list[str], **kwargs: object) -> subprocess.CompletedProcess[str]:
        if cmd[0] == "cargo":
            cargo_calls.append(cmd)
            return subprocess.CompletedProcess(
                cmd, returncode, stdout=stdout, stderr=stderr
            )
        return _REAL_RUN(cmd, **kwargs)  # type: ignore[arg-type]

    monkeypatch.setattr(client_phone.subprocess, "run", fake_run)
    return cargo_calls


def test_run_reuses_fresh_build_diagnostics_on_unchanged_inputs(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    workspace = _init_repo(tmp_path)
    monkeypatch.setattr(client_paths, "WORKSPACE", workspace)
    monkeypatch.setattr(android_sdk, "ndk_tools", lambda: Path("/nonexistent"))
    results_file = tmp_path / "results.jsonl"
    monkeypatch.setenv(RESULTS_ENV, str(results_file))

    calls = _fake_cargo(monkeypatch, FINISHED)
    assert client_phone.main([client_phone.FAMILY, "build"]) == 0
    assert len(calls) == 1

    assert client_phone.main([client_phone.FAMILY, "run", IOS.check]) == 0
    assert len(calls) == 1
    assert json.loads(results_file.read_text())["outcome"] == "pass"


def test_run_invalidates_cached_diagnostics_when_source_changes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    workspace = _init_repo(tmp_path)
    monkeypatch.setattr(client_paths, "WORKSPACE", workspace)
    monkeypatch.setattr(android_sdk, "ndk_tools", lambda: Path("/nonexistent"))
    results_file = tmp_path / "results.jsonl"
    monkeypatch.setenv(RESULTS_ENV, str(results_file))

    calls = _fake_cargo(monkeypatch, FINISHED)
    assert client_phone.main([client_phone.FAMILY, "build"]) == 0
    assert len(calls) == 1

    (workspace / "lib.rs").write_text("pub fn changed() {}\n", encoding="utf-8")
    assert client_phone.main([client_phone.FAMILY, "run", IOS.check]) == 0
    assert len(calls) == 2
    assert json.loads(results_file.read_text())["outcome"] == "pass"


def _commit(root: Path, path: str, text: str) -> None:
    file = root / path
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(text, encoding="utf-8")
    subprocess.run(["git", "add", path], cwd=root, check=True)
    subprocess.run(["git", "commit", "-q", "-m", path], cwd=root, check=True)


def test_paired_checks_prepare_once_until_a_native_input_changes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A train's candidates are different commits. Only one that changes what a phone build
    reads compiles again, and each platform still reports its diagnostics."""
    workspace = _init_repo(tmp_path)
    monkeypatch.setattr(client_paths, "WORKSPACE", workspace)
    monkeypatch.setattr(android_sdk, "ndk_tools", lambda: tmp_path)
    monkeypatch.setattr(android_sdk, "native_env", lambda _target: {"CC": "ndk"})
    results_file: Path = tmp_path / "results.jsonl"
    monkeypatch.setenv(RESULTS_ENV, str(results_file))
    output = "\n".join([warning("client/lib.rs", 1, "unused import"), FINISHED])
    calls = _fake_cargo(monkeypatch, output)
    paired = [client_phone.FAMILY, "run", IOS.check, ANDROID.check]

    def outcomes() -> list[tuple[str, str]]:
        lines = [json.loads(line) for line in results_file.read_text().splitlines()]
        results_file.unlink()
        return [(line["check"], line["outcome"]) for line in lines]

    both = [(IOS.check, "fail"), (ANDROID.check, "fail")]
    assert client_phone.main(paired) == 1
    assert (len(calls), outcomes()) == (2, both)

    _commit(tmp_path, "docs/notes.md", "an unrelated candidate\n")
    assert client_phone.main([client_phone.FAMILY, "build"]) == 0
    assert client_phone.main(paired) == 1
    assert (len(calls), outcomes()) == (2, both)

    _commit(tmp_path, "data/words/game.ftl", "hello = Hello\n")
    assert client_phone.main(paired) == 1
    assert (len(calls), outcomes()) == (4, both)


def test_a_failed_build_is_not_replayed_at_another_commit(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    workspace = _init_repo(tmp_path)
    monkeypatch.setattr(client_paths, "WORKSPACE", workspace)
    monkeypatch.setenv(RESULTS_ENV, str(tmp_path / "results.jsonl"))
    calls = _fake_cargo(monkeypatch, "", returncode=101, stderr="No space left")
    paired = [client_phone.FAMILY, "run", IOS.check]

    assert client_phone.main(paired) == 1
    _commit(tmp_path, "docs/notes.md", "another candidate\n")
    assert client_phone.main(paired) == 1
    assert len(calls) == 2


def test_the_reuse_key_covers_every_family_input() -> None:
    import tomllib

    from vellum_tools import paths

    text = (paths.REPO / "ignite/checks/client.toml").read_text(encoding="utf-8")
    family = tomllib.loads(text)["family"][client_phone.FAMILY]
    for entry in family["inputs"]:
        if not entry.startswith("crate-lib:"):
            path = entry.removesuffix("/**")
            assert any(
                path == key or path.startswith(f"{key}/")
                for key in client_phone.KEY_PATHS
            ), entry


def test_run_reuses_warnings_and_build_script_failures_identically(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    workspace = _init_repo(tmp_path)
    monkeypatch.setattr(client_paths, "WORKSPACE", workspace)
    monkeypatch.setattr(android_sdk, "ndk_tools", lambda: Path("/nonexistent"))

    warn_out = "\n".join(
        [
            json.dumps({"reason": "compiler-artifact", "package_id": "ignored"}),
            warning("client/lib.rs", 1, "unused import"),
            FINISHED,
        ]
    )
    warn_results = tmp_path / "warn.jsonl"
    monkeypatch.setenv(RESULTS_ENV, str(warn_results))
    calls = _fake_cargo(monkeypatch, warn_out, returncode=0)
    assert client_phone.main([client_phone.FAMILY, "build"]) == 0
    assert client_phone.main([client_phone.FAMILY, "run", IOS.check]) == 1
    assert len(calls) == 1
    warn_line = json.loads(warn_results.read_text())
    assert warn_line["outcome"] == "fail"
    assert warn_line["at"] == "client/lib.rs:1"
    assert "unused import" in warn_line["message"]

    (workspace / "lib.rs").write_text("pub fn broken() {}\n", encoding="utf-8")
    fail_results = tmp_path / "fail.jsonl"
    monkeypatch.setenv(RESULTS_ENV, str(fail_results))
    calls = _fake_cargo(
        monkeypatch, "", returncode=101, stderr="error: failed to run custom build"
    )
    assert client_phone.main([client_phone.FAMILY, "build"]) == 0
    assert client_phone.main([client_phone.FAMILY, "run", IOS.check]) == 1
    assert len(calls) == 1
    fail_line = json.loads(fail_results.read_text())
    assert fail_line["outcome"] == "fail"
    assert "failed to run custom build" in fail_line["message"]
