"""The phone clippy family: how Cargo's JSON stream for one target becomes the target's result,
and that a machine without the Android NDK reports the Android check as `cannot-run`."""

from __future__ import annotations

import json
from pathlib import Path

import pytest

from vellum_tools import android_sdk
from vellum_tools.ignite import RESULTS_ENV, Result
from vellum_tools.ignite import client_phone

IOS: client_phone.Phone = client_phone.PHONES[0]
ANDROID: client_phone.Phone = client_phone.PHONES[1]
FINISHED: str = json.dumps({"reason": "build-finished", "success": True})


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
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """The product build only warms the target directory: the check reports clippy's verdict."""
    ran: list[list[str]] = []

    def fake_run(cmd: list[str], **_: object) -> object:
        ran.append(cmd)
        return None

    monkeypatch.setattr(client_phone.subprocess, "run", fake_run)
    monkeypatch.setattr(android_sdk, "ndk_tools", lambda: Path("/nonexistent"))
    assert client_phone.main([client_phone.FAMILY, "build"]) == 0
    assert [c[c.index("--target") + 1] for c in ran] == [IOS.target]
