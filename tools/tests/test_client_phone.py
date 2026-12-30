"""`just client ios-smoke` and `android-smoke`: how they wait on the app's frame log. A run passes
when the log holds its summary, and fails at once when the app writes an error or exits.
"""

import argparse
import json
import subprocess
from collections.abc import Callable
from functools import partial
from pathlib import Path
from types import SimpleNamespace
from typing import Any

import pytest

from vellum_tools import cache_prune, system
from vellum_tools.client import (
    app,
    cargo,
    cli,
    ios_smoke,
    phone,
    phone_build,
    phone_log,
)

RUN: str = json.dumps({"run": {"adapter": "a GPU (Vulkan)"}})
SUMMARY: str = json.dumps({"summary": {"frames": 3, "first_shown_ms": 0.0}})


@pytest.mark.parametrize(
    "build",
    [cli.shared_build, partial(cli.scoped_build, "client"), app.build],
    ids=["shared", "scoped", "smoke"],
)
@pytest.mark.parametrize("initial_gb", [18, 19, 20])
def test_cloud_host_build_makes_room_before_starting_cargo(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    build: Callable[[], int],
    initial_gb: int,
) -> None:
    checkout = tmp_path / "checkout"
    workspace = checkout / "client"
    cache = tmp_path / "cache"
    session_dir = tmp_path / "session"
    session_dir.mkdir()
    (session_dir / "session.json").write_text('{"tokens": {"session": "test"}}')
    monkeypatch.setenv("IGNITE_CLOUD_DIR", str(session_dir))
    monkeypatch.setenv("VELLUM_CACHE", str(cache))
    monkeypatch.setenv("CARGO_BUILD_BUILD_DIR", str(checkout / "target"))
    monkeypatch.setenv("CARGO_TARGET_DIR", str(workspace / "target"))
    monkeypatch.setattr(cargo.paths, "WORKSPACE", workspace)
    monkeypatch.setattr(cache_prune.paths, "main_checkout", lambda: checkout)
    idle: Path = checkout / "target" / "release" / "old-object"
    active = checkout / "target" / "search" / "in-use-object"
    kept: tuple[Path, ...] = (
        checkout / "target" / "debug" / "deps" / "libapp_client_tests.rlib",
        workspace / "target" / "debug" / "deps" / "libvellum_update.rlib",
        workspace / "src" / "saved-work.rs",
        active,
    )
    for path in (*kept, idle):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("data")

    def free_gb() -> int:
        return initial_gb + int(not idle.exists())

    commands: list[list[str]] = []

    def run(arguments: list[str], _env: dict[str, str] | None) -> int:
        assert free_gb() >= 20
        assert all(path.is_file() for path in kept)
        commands.append(arguments)
        return 0

    monkeypatch.setattr(
        cache_prune.shutil,
        "disk_usage",
        lambda _: SimpleNamespace(free=free_gb() * 10**9),
    )
    monkeypatch.setattr(cargo, "run", run)
    monkeypatch.setattr(cli.workspace, "side_scope", lambda _: ["--workspace"])
    with system.file_lock(active.parent / ".cargo-build-lock"):
        if initial_gb == 18:
            with pytest.raises(
                SystemExit, match=r"(?s)only 19\.0 GB free.*Free space.*retry"
            ):
                build()
            assert commands == []
        else:
            assert build() == 0
            assert len(commands) == 1 and commands[0][0] == "build"
    assert idle.exists() == (initial_gb == 20)
    assert all(path.is_file() for path in kept)


def test_the_wait_ends_with_the_log_once_it_holds_a_summary(
    capsys: pytest.CaptureFixture[str],
) -> None:
    reads = iter([None, RUN, f"{RUN}\n{SUMMARY}\n"])
    log = phone.wait_for_log(
        lambda: next(reads), lambda: True, lambda: "", "smoke", pause=lambda s: None
    )
    assert log == f"{RUN}\n{SUMMARY}\n"
    assert "smoke: adapter a GPU (Vulkan)" in capsys.readouterr().out


def test_an_error_or_an_exit_ends_the_wait_with_no_log(
    capsys: pytest.CaptureFixture[str],
) -> None:
    error = phone.wait_for_log(
        lambda: RUN, lambda: True, lambda: "panic: no surface", "smoke"
    )
    assert error is None
    assert "panic: no surface" in capsys.readouterr().out
    exited = phone.wait_for_log(lambda: None, lambda: False, lambda: "", "smoke")
    assert exited is None
    assert "exited before the recording ended" in capsys.readouterr().out


def test_a_torn_last_line_is_skipped() -> None:
    assert phone_log.lines(f'{RUN}\n{{"summ') == [json.loads(RUN)]


def touch_log(*, top: float, returned: bool) -> str:
    return "\n".join(
        json.dumps({"input": {kind: event}})
        for kind, event in [
            ("surface", {"width": 400, "height": 800, "top": top}),
            *[
                ("pointer", {"id": 1, "kind": "Touch", "phase": phase})
                for phase in ("Down", "Up", "Down", "Move", "Up")
            ],
            ("key", {"code": "Back", "phase": "Down"}),
            ("key", {"code": "Back", "phase": "Up"}),
            ("surface", {"width": 800, "height": 400}),
            *([("surface", {"width": 400, "height": 800})] if returned else []),
            ("open_console", {}),
        ]
    )


def test_android_touch_log_accepts_input_rotation_insets_and_idle() -> None:
    log = touch_log(top=24, returned=True)
    assert phone_log.android_touch_faults(log, (400, 800), 42, 42) == []


def test_android_touch_log_rejects_missing_input_insets_rotation_or_idle() -> None:
    log = touch_log(top=0, returned=False).replace('"Up"', '"Cancel"')
    faults = phone_log.android_touch_faults(log, (400, 800), 42, 43)
    assert any("touch id 1" in fault for fault in faults)
    assert any("Back down and up" in fault for fault in faults)
    assert any("rotate and return" in fault for fault in faults)
    assert any("top inset" in fault for fault in faults)
    assert any("got 1" in fault for fault in faults)
    assert phone_log.android_touch_faults(
        touch_log(top=24, returned=True), (400, 800), 0, 0
    )


SUSPEND = {"input": {"lifecycle": {"event": "Suspended"}}}
RESUME = {"input": {"lifecycle": {"event": "Resumed"}}}
LOW_MEMORY = {"input": {"lifecycle": {"event": "LowMemory"}}}
SURFACE = {"input": {"surface": {"width": 400, "height": 800}}}
SHOWN = {"lifecycle_shown_ms": 4000}
HOST = "surface-lost\nhaptic\nshare\nopen-url\n"


def test_phone_lifecycle_accepts_surface_recreation_and_platform_requests() -> None:
    log = "\n".join(
        [
            RUN,
            *(
                json.dumps(line)
                for line in (SUSPEND, RESUME, SURFACE, SHOWN, LOW_MEMORY)
            ),
            SUMMARY,
        ]
    )
    assert phone_log.lifecycle_faults(log, HOST) == []


def test_phone_lifecycle_rejects_frames_in_the_background_and_events_out_of_order() -> (
    None
):
    entries = (LOW_MEMORY, SUSPEND, SHOWN, RESUME, SHOWN, SURFACE)
    log = "\n".join([RUN, *(json.dumps(line) for line in entries)])
    assert phone_log.lifecycle_faults(
        log, "haptic\nshare failed: IOException\nopen-url\n"
    ) == [
        "a frame was shown while suspended",
        "no LowMemory after Resumed",
        "no frame shown on the resumed surface",
        "the fixture did not finish after resume",
        "host.log did not record surface-lost",
        "host.log did not record share",
    ]


def test_ios_lifecycle_requires_a_post_resume_summary_and_showing_the_new_surface() -> (
    None
):
    log = "\n".join(
        [
            RUN,
            SUMMARY,
            *(
                json.dumps(line)
                for line in (SUSPEND, RESUME, SHOWN, SURFACE, LOW_MEMORY)
            ),
        ]
    )
    assert phone_log.lifecycle_faults(log, HOST) == [
        "no frame shown on the resumed surface",
        "the fixture did not finish after resume",
    ]


def ios_touch_log(*inputs: dict[str, Any]) -> list[dict[str, Any]]:
    log: list[dict[str, Any]] = [{"run": {}}]
    log.extend({"input": line} for line in inputs)
    return log


def pointer(id: int, phase: str) -> dict[str, Any]:
    return {"pointer": {"id": id, "kind": "Touch", "phase": phase, "x": 1.0, "y": 1.0}}


def surface(width: float, height: float, top: float) -> dict[str, Any]:
    return {
        "surface": {
            "width": width,
            "height": height,
            "scale": 3.0,
            "top": top,
        }
    }


SUSPENDED: dict[str, Any] = {
    "lifecycle": {"event": "Suspended"},
    "since_frame_ms": 2500.0,
}


def test_a_touch_log_with_every_event_and_an_idle_end_has_no_faults() -> None:
    log = ios_touch_log(
        surface(393, 852, 59),
        pointer(1, "Down"),
        pointer(1, "Up"),
        pointer(1, "Down"),
        pointer(2, "Down"),
        pointer(1, "Up"),
        pointer(2, "Up"),
        surface(852, 393, 0),
        surface(393, 852, 59),
        {"open_console": {}},
        SUSPENDED,
    )
    assert phone_log.ios_touch_faults(log) == ([], 2500.0)


def test_a_touch_log_names_each_missing_event() -> None:
    # Two fingers one after the other, a resize that is not a rotation, no inset, and a frame
    # drawn just before the app was suspended.
    log = ios_touch_log(
        surface(393, 852, 0),
        pointer(1, "Down"),
        pointer(1, "Up"),
        pointer(2, "Down"),
        pointer(2, "Up"),
        surface(400, 852, 0),
        {"lifecycle": {"event": "Suspended"}, "since_frame_ms": 16.0},
    )
    faults, idle = phone_log.ios_touch_faults(log)
    assert idle == 16.0
    assert faults == [
        "no touches with ids 1 and 2 down at the same time",
        "no two surfaces whose width and height swap",
        "no surface with a nonzero top safe-area inset",
        "three-finger hold did not send OpenConsole",
        "the app drew a frame 16 ms before it was suspended, in the final 2000 ms of idle",
    ]
    assert phone_log.ios_touch_faults(ios_touch_log(pointer(2, "Down")))[0][:1] == [
        "no touch down and up for id 1"
    ]
    assert (
        "the app was not suspended after a frame" in phone_log.ios_touch_faults([])[0]
    )


def test_a_device_build_carries_head_only_from_a_tree_without_edits(
    tmp_path: Path,
) -> None:
    def git(*args: str) -> str:
        return subprocess.run(
            ["git", *args], cwd=tmp_path, capture_output=True, text=True, check=True
        ).stdout.strip()

    git("init", "-q")
    (tmp_path / "file").write_text("a")
    git("add", "file")
    git("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "a")
    assert phone_build.device_commit(tmp_path) == git("rev-parse", "HEAD")
    (tmp_path / "file").write_text("b")
    assert phone_build.device_commit(tmp_path) is None


@pytest.mark.parametrize(
    ("target", "kind", "output"),
    [
        ("aarch64-apple-ios", "staticlib", "ios/iphoneos/lib/libvellum_client.a"),
        (
            "aarch64-apple-ios-sim",
            "staticlib",
            "ios/iphonesimulator/lib/libvellum_client.a",
        ),
        (
            "aarch64-linux-android",
            "cdylib",
            "android/jniLibs/arm64-v8a/libvellum_client.so",
        ),
    ],
)
def test_phone_hosts_package_the_final_app(
    target: str, kind: str, output: str, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(phone_build.paths, "cache", lambda: tmp_path)
    monkeypatch.setattr(phone_build, "require_phone_build_space", lambda *a, **kw: None)
    monkeypatch.setattr(
        phone_build, "ios_project", lambda root, crate: root / "project"
    )
    sdk = phone_build.android_sdk
    monkeypatch.setattr(sdk, "build_abis", lambda: ["arm64-v8a"])
    monkeypatch.setattr(sdk, "ndk_tools", lambda: tmp_path / "bin")
    monkeypatch.setattr(sdk, "native_env", lambda target: {})
    monkeypatch.setattr(phone_build.mobile_sdk, "android_env", lambda: {})
    runtime = tmp_path / "sysroot/usr/lib" / target
    runtime.mkdir(parents=True)
    (runtime / "libc++_shared.so").touch()
    artifact: Path = tmp_path / ("libvellum_app" + Path(output).suffix)
    artifact.write_bytes(b"game")
    commands: list[list[str]] = []

    def run(command: list[str], **kwargs: object) -> subprocess.CompletedProcess[str]:
        if command[0] != "cargo":
            return subprocess.CompletedProcess(command, 0)
        commands.append(command)
        messages = [
            json.dumps(
                {
                    "reason": "compiler-artifact",
                    "target": {"name": name},
                    "filenames": [str(path)],
                }
            )
            for name, path in [
                ("vellum_app", artifact),
                ("vellum_client", tmp_path / artifact.name.replace("app", "client")),
            ]
        ]
        return subprocess.CompletedProcess(command, 0, stdout="\n".join(messages))

    monkeypatch.setattr(phone_build.subprocess, "run", run)
    if kind == "cdylib":
        phone_build.android_apk()
    else:
        phone_build.ios_app(output.split("/")[1], release=True, sign=False)
    (command,) = commands
    assert command[:7] == [
        "cargo",
        "rustc",
        "-p",
        "vellum_app",
        "--lib",
        "--crate-type",
        kind,
    ]
    assert command[command.index("--target") + 1] == target
    assert "--locked" in command and ("--release" in command) == (kind == "staticlib")
    assert "--no-default-features" not in command and "--features" not in command
    assert (
        tmp_path / phone_build.paths.build_lock().stem / output
    ).read_bytes() == b"game"


@pytest.mark.parametrize("hung", [None, "build", "replay"])
def test_a_timeout_names_the_build_or_the_replay_phase(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    hung: str | None,
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    container: Path = tmp_path / "container"
    now: list[float] = [0.0]
    launches: list[list[str]] = []

    def advance(seconds: float) -> None:
        now[0] += seconds

    def run(command: list[str], **options: Any) -> subprocess.CompletedProcess[str]:
        output = ""
        if command[0] == "xcodebuild":
            # A compile slower than the replay limit still reaches the replay.
            limit = options["timeout"]
            advance(limit if hung == "build" else phone_log.REPLAY_LIMIT_S - 1)
            if hung == "build":
                raise subprocess.TimeoutExpired(command, limit)
        elif command[:3] == ["xcrun", "simctl", "launch"]:
            launches.append(command)
            if hung is None:
                log = container / "Documents" / "frames.jsonl"
                log.write_text(f"{RUN}\n{SUMMARY}\n")
            output = f"{phone.BUNDLE}: 123"
        elif "--write-fixture" in command:
            Path(command[-1]).write_text("{}")
        return subprocess.CompletedProcess(command, 0, output, "")

    def library(*_args: object, **_options: object) -> Path:
        built = tmp_path / "libvellum_app.a"
        built.write_text("library")
        return built

    clock = SimpleNamespace(monotonic=lambda: now[0], sleep=advance, time=lambda: 0.0)
    monkeypatch.setattr(phone_log, "time", clock)
    monkeypatch.setattr(subprocess, "run", run)
    monkeypatch.setattr(phone_build, "require_phone_build_space", lambda *a, **k: None)
    monkeypatch.setattr(phone_build, "library", library)
    monkeypatch.setattr(phone_build, "ios_project", lambda *a: tmp_path / "project")
    monkeypatch.setattr(app, "build", lambda: 0)
    monkeypatch.setattr(app, "report", lambda _: "report")
    monkeypatch.setattr(ios_smoke.mobile, "simulator", lambda: ("udid", True))
    monkeypatch.setattr(ios_smoke.mobile, "boot", lambda _: None)
    monkeypatch.setattr(ios_smoke.mobile, "install", lambda *a: None)
    monkeypatch.setattr(ios_smoke.mobile, "alive", lambda _: True)
    monkeypatch.setattr(
        ios_smoke.mobile,
        "run",
        lambda *a: subprocess.CompletedProcess(a, 0, str(container), ""),
    )
    parser = argparse.ArgumentParser()
    ios_smoke.ios_smoke_arguments(parser)

    code = phone.checked(ios_smoke.run_ios_smoke)(parser.parse_args([]))

    output = capsys.readouterr()
    assert len(launches) == (0 if hung == "build" else 1)
    if hung is None:
        assert code == 0
        assert "timed out" not in output.out + output.err
    elif hung == "build":
        assert code != 0
        assert "the build phase timed out" in output.err
    else:
        assert code == 1
        assert "the replay phase timed out" in output.out


def test_a_card_moment_is_written_into_its_card_folder(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    def write(command: list[str], check: bool) -> subprocess.CompletedProcess[str]:
        Path(command[-1]).write_text("[]", encoding="utf-8")
        return subprocess.CompletedProcess(command, 0)

    monkeypatch.setattr(phone.app, "build", lambda: 0)
    monkeypatch.setattr(phone.subprocess, "run", write)
    written = phone.write_fixtures(("a-card/a-moment",), tmp_path)
    assert written == [tmp_path / "a-card" / "a-moment.json"]
    assert written[0].read_text(encoding="utf-8") == "[]"
