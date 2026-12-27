"""The client's phone spike (docs/vellum-3d.md, 'Hosts'): `just client ios-smoke` and
`just client android-smoke` build the app's library and its small Swift or Kotlin host, install it
in the headless iOS Simulator or Android emulator, replay a recording, wait for its frame log
to say the first frame was shown and the recording's last script ended, save a PNG of the
screen and exit. `just client ios-smoke --touch` instead runs a UI test that touches and rotates a
live game, and reads the frame log for proof that each event arrived and that the app stopped
drawing while idle. `just client ios-device` does the same on the user's paired iPhone, and only when
he asked for it.

A phone has no recordings pack and no engine to build one, so each recording is written to a
file on the Mac (`vellum --fixture <name> --write-fixture <path>`) and copied into the app's
data folder, where the app reads it and writes its frame log.

These commands are not part of any automatic check.
"""

from __future__ import annotations

import argparse
import importlib
import json
import os
import shutil
import subprocess
import sys
import time
from collections.abc import Callable, Iterator
from contextlib import contextmanager, nullcontext
from pathlib import Path
from typing import Any

from .. import deps, paths as repo_paths, system
from .. import mobile_sdk as mobile
from . import app, paths, phone_build, phone_ota
from .command import Command
from .phone_build import android_apk as android_apk, ios_app as ios_app
from .phone_log import (
    REPLAY_LIMIT_S,
    android_touch_faults,
    lifecycle_faults,
    lines,
    logged_inputs,
    rotated_and_returned,
    surface_sizes,
    wait_for_log as wait_for_log,
)

# Different from the Tauri app's com.playvellum, so both can be installed.
BUNDLE = "com.playvellum"
ACTIVITY = f"{BUNDLE}/.MainActivity"
FIXTURE = "verbs-zones"
# What `ios-device` replays, in order: the recording and the largest gated board.
DEVICE_FIXTURES = ("verbs-zones", "stress-255")
# How long a device step may wait on a prompt for signing, trust or unlock.
DEVICE_LIMIT_S = 600
# The library's error log in the app's data folder (`ERRORS` in vellum_client's src/ffi), and the
# log of the warnings wgpu reports through the `log` crate.
ERRORS = "vellum.log"
LIBRARY_LOG = "wgpu.log"
# The Android emulator of these commands: an AVD and a port of their own, so that they never
# disturb the one `just android-smoke` uses, and so that each run can boot it with or without
# Vulkan.
AVD = "vellum3d_phone"
PORT = 5586
SERIAL = f"emulator-{PORT}"
# The emulator option that hides Vulkan from the system image, so wgpu falls back to OpenGL
# ES 3.0.
NO_VULKAN = ("-feature", "-Vulkan")


def out_dir(kind: str) -> Path:
    """`$VELLUM_CACHE/b3d/<kind>`, where builds and runs leave their files."""
    path = paths.cache() / kind
    path.mkdir(parents=True, exist_ok=True)
    return path


def run_name() -> str:
    """A name no other run shares: the start time and this process."""
    return f"{int(time.time() * 1000)}-{os.getpid()}"


def write_fixtures(names: tuple[str, ...], folder: Path) -> list[Path]:
    """Writes each recording to `<folder>/<name>.json` with the desktop app."""
    if app.build() != 0:
        raise SystemExit("the desktop app, which writes the recordings, did not build")
    written = []
    for name in names:
        path = folder / f"{name}.json"
        command = [str(app.BINARY), "--fixture", name, "--write-fixture", str(path)]
        if subprocess.run(command, check=False).returncode != 0:
            raise SystemExit(f"the recording {name} could not be written")
        written.append(path)
    return written


def finish(label: str, log: str | None, png: Path) -> int:
    """Saves the log beside the PNG, prints its report, and says whether the run passed."""
    if log is None:
        print(f"{label}: FAILED")
        return 1
    saved = png.with_suffix(".jsonl")
    saved.write_text(log, encoding="utf-8")
    summary = next(line["summary"] for line in lines(log) if "summary" in line)
    print(app.report(saved))
    print(f"{label}: screen {png}")
    passed = summary.get("first_shown_ms") is not None
    print(f"{label}: {'passed' if passed else 'FAILED: no frame was shown'}")
    return 0 if passed else 1


# The iOS Simulator and the iPhone.


def ios_device_arguments(parser: argparse.ArgumentParser) -> None:
    parser.add_argument(
        "--retry",
        action="store_true",
        help="resume a failed dashboard install or launch on the same device",
    )
    parser.add_argument("--no-install", action="store_true", help="build and sign only")
    parser.add_argument(
        "--no-sign", action="store_true", help="build unsigned and skip installation"
    )
    parser.add_argument(
        "--live",
        action="store_true",
        help="launch a live app instead of replaying recordings",
    )
    parser.add_argument(
        "--user-asked",
        action="store_true",
        help="let an agent install: the user asked in chat for the app on their phone",
    )
    parser.add_argument(
        "--ota",
        action="store_true",
        help="serve an install page over Tailscale instead, for a phone off the Mac's Wi-Fi",
    )
    # Without either flag the install goes to the first paired device that devicectl lists,
    # whose order the caller cannot control when an iPhone and an iPad are both paired.
    family = parser.add_mutually_exclusive_group()
    family.add_argument(
        "--iphone",
        action="store_const",
        const="iphone",
        dest="family",
        help="install on the paired iPhone, not on another paired device",
    )
    family.add_argument(
        "--ipad",
        action="store_const",
        const="ipad",
        dest="family",
        help="install on the paired iPad, not on another paired device",
    )


def devicectl(*args: str) -> subprocess.CompletedProcess[str]:
    """`xcrun devicectl` with `args`, ended after `DEVICE_LIMIT_S` when it waits on a prompt
    nobody answers."""
    try:
        return subprocess.run(
            ["xcrun", "devicectl", *args],
            capture_output=True,
            text=True,
            check=False,
            timeout=DEVICE_LIMIT_S,
        )
    except subprocess.TimeoutExpired:
        raise SystemExit(
            f"ios-device: devicectl {args[0]} {args[1]} waited {DEVICE_LIMIT_S} s, so the"
            " phone counts as not reachable (locked, or a trust prompt nobody answered)"
        ) from None


def device_stamp() -> str | None:
    """`phone_build.device_commit` for the checkout, saying when there is none."""
    commit = phone_build.device_commit(repo_paths.REPO)
    if commit is None:
        print(
            "ios-device: the checkout has uncommitted edits, so this build carries the"
            " development stamp and uploads no bug report"
        )
    return commit


def run_ios_device(args: argparse.Namespace) -> int:
    if args.retry and (
        not args.live or not args.family or args.no_install or args.no_sign or args.ota
    ):
        print("ios-device: --retry requires a live install with --iphone or --ipad")
        return 2
    if args.ota:
        bundle = ios_app("iphoneos", release=True, sign=True, commit=device_stamp())
        return phone_ota.serve(bundle, out_dir("ota"))
    install = not (args.no_install or args.no_sign)
    if install and repo_paths.is_agent() and not args.user_asked:
        print(
            "ios-device: agents install to the phone only when the user asks"
            " (--user-asked); otherwise use --no-install or --no-sign",
            file=sys.stderr,
        )
        return 2
    paired = mobile.paired_device(args.family) if install else None
    if install and paired is None:
        named = {"iphone": "iPhone", "ipad": "iPad"}.get(
            args.family or "", "iPhone or iPad"
        )
        print(f"ios-device: no {named} is paired with this Mac, so none is reachable")
        return 1
    if (
        paired
        and args.live
        and args.family
        and (args.retry or os.environ.get("IGNITE_ACTION") == args.family)
    ):
        # Each dashboard action has its own checkout. Share the path to the signed
        # app across actions and prevent a fresh build from replacing it mid-install.
        pending = out_dir("ios-retry") / f"{args.family}.json"
        with system.file_lock(pending.with_suffix(".lock")):
            return install_ios(args, paired, pending)
    return install_ios(args, paired)


def install_ios(
    args: argparse.Namespace, paired: str | None, pending: Path | None = None
) -> int:
    installed = False
    if args.retry:
        assert pending is not None
        if not pending.exists():
            print("ios-device: no failed install or launch to retry")
            return 1
        device, path, installed = json.loads(pending.read_text())
        if device != paired:
            print("ios-device: pair the original device to retry")
            return 1
        bundle = Path(path)
        if not installed and not bundle.is_dir():
            print("ios-device: the signed app is gone. Start a new build.")
            return 1
    else:
        if pending:
            pending.unlink(missing_ok=True)
        try:
            bundle = ios_app(
                "iphoneos", release=True, sign=not args.no_sign, commit=device_stamp()
            )
        except subprocess.TimeoutExpired:
            print(f"ios-device: the build waited {phone_build.XCODE_LIMIT_S} s")
            return 1
    print(f"ios-device: {bundle}")
    if paired is None:
        return 0
    if not installed:
        system.ignite_step("Installing")
        if pending:
            system.write_atomic_text(pending, json.dumps([paired, str(bundle), False]))
        result = devicectl("device", "install", "app", "--device", paired, str(bundle))
        if result.returncode != 0:
            print(f"ios-device: install failed: {result.stderr.strip()}")
            return 1
        if pending:
            system.write_atomic_text(pending, json.dumps([paired, str(bundle), True]))
    if args.live:
        system.ignite_step("Launching")
        launched = devicectl(
            "device",
            "process",
            "launch",
            "--device",
            paired,
            "--terminate-existing",
            BUNDLE,
        )
        if launched.returncode != 0:
            print(f"ios-device: launch failed: {launched.stderr.strip()}")
        elif pending:
            pending.unlink()
        return launched.returncode
    return replay_on_device(paired)


def replay_on_device(udid: str) -> int:
    run = out_dir("phone") / f"{run_name()}-iphone"
    run.mkdir()
    fixtures = write_fixtures(DEVICE_FIXTURES, run)
    container: list[str] = [
        *["--domain-type", "appDataContainer", "--domain-identifier", BUNDLE]
    ]
    failed = 0
    for fixture in fixtures:
        name: str = fixture.stem
        copied = devicectl(
            *["device", "copy", "to", "--device", udid, *container],
            *["--source", str(fixture), "--destination", f"Documents/{fixture.name}"],
        )
        if copied.returncode != 0:
            print(f"ios-device: copying {name} failed: {copied.stderr.strip()}")
            return 1
        launched = devicectl(
            *["device", "process", "launch", "--device", udid, "--terminate-existing"],
            *[
                "--environment-variables",
                json.dumps({"VELLUM_CLIENT_FIXTURE": name}),
                BUNDLE,
            ],
        )
        if launched.returncode != 0:
            print(f"ios-device: launch failed: {launched.stderr.strip()}")
            return 1
        pulled = run / f"{name}-documents"

        def read(pulled: Path = pulled, started: float = time.time()) -> str | None:
            shutil.rmtree(pulled, ignore_errors=True)
            devicectl(
                *["device", "copy", "from", "--device", udid, *container],
                *["--source", "Documents", "--destination", str(pulled)],
            )
            logs = [
                path
                for path in pulled.rglob("*.jsonl")
                if int(path.name.split("-", 1)[0]) >= started * 1000 - 60_000
                and (lines(path.read_text(encoding="utf-8")) or [{}])[0]
                .get("run", {})
                .get("fixture")
                == name
            ]
            return max(logs).read_text(encoding="utf-8") if logs else None

        log = wait_for_log(read, lambda: True, lambda: "", f"ios-device {name}")
        failed |= finish(f"ios-device {name}", log, run / f"{name}.png")
    return failed


# The Android emulator.


def adb_binary() -> Path:
    return system.exe(mobile.ANDROID_HOME / "platform-tools" / "adb")


def emulator_binary() -> Path:
    return system.exe(mobile.ANDROID_HOME / "emulator" / "emulator")


def adb(*args: str, stdin: Path | None = None) -> subprocess.CompletedProcess[str]:
    with stdin.open("rb") if stdin else open(os.devnull, "rb") as source:
        done = subprocess.run(
            [str(adb_binary()), "-s", SERIAL, *args],
            stdin=source,
            capture_output=True,
            check=False,
        )
    # adb on Windows ends each line from the device with "\r\n", which breaks every parse of
    # its output that splits or partitions on "\n".
    return subprocess.CompletedProcess(
        done.args,
        done.returncode,
        done.stdout.decode(errors="replace").replace("\r\n", "\n"),
        done.stderr.decode(errors="replace").replace("\r\n", "\n"),
    )


def ensure_avd() -> None:
    listed = subprocess.run(
        [str(emulator_binary()), "-list-avds"],
        capture_output=True,
        text=True,
        check=True,
    )
    if AVD in listed.stdout.split():
        return
    subprocess.run(
        [
            str(mobile.android_manager("avdmanager")),
            *[
                "create",
                "avd",
                "--name",
                AVD,
                "--package",
                mobile.android_system_image(),
            ],
            *["--device", "pixel_8"],
        ],
        input="no\n",  # No custom hardware profile.
        text=True,
        env=mobile.android_env(),
        stdout=subprocess.DEVNULL,
        check=True,
    )


def start_emulator(gles: bool, window: bool = False) -> subprocess.Popen[bytes]:
    """Cold-boots the emulator, without Vulkan when `gles`, and waits for it."""
    ensure_avd()
    started = time.monotonic()
    proc = subprocess.Popen(
        [
            *[str(emulator_binary()), "-avd", AVD],
            *["-port", str(PORT), "-no-boot-anim"],
            *([] if window else ["-no-window", "-no-audio"]),
            "-no-snapshot",
            *(NO_VULKAN if gles else ()),
        ],
        stdin=subprocess.DEVNULL,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        env=mobile.android_env(),
    )
    while adb("shell", "getprop", "sys.boot_completed").stdout.strip() != "1":
        if proc.poll() is not None:
            raise SystemExit(f"android: the emulator exited ({proc.returncode})")
        if time.monotonic() - started > REPLAY_LIMIT_S:
            proc.kill()
            raise SystemExit(
                f"android: the emulator did not boot in {REPLAY_LIMIT_S} s"
            )
        time.sleep(1)
    print(f"android: emulator booted in {time.monotonic() - started:.0f} s")
    return proc


def adb_checked(*args: str) -> str:
    result = adb(*args)
    if result.returncode:
        # `adb install` prints its push progress on stderr and the reason it failed on stdout.
        output = "\n".join(
            s.strip() for s in (result.stderr, result.stdout) if s.strip()
        )
        raise SystemExit(f"adb {' '.join(args)}: {output}")
    return result.stdout.strip()


def app_crashes() -> str:
    """The app's crash reports in the device's crash log, without other apps' crashes, such
    as the Google app that crashes while the x86_64 emulator image boots. Each report is a run
    of lines from one process (the app's own, or the crash dumper's) that names the bundle.
    """
    text = adb("logcat", "-d", "-b", "crash", "-v", "threadtime").stdout
    return "\n".join(app_crash_reports(text))


def app_crash_reports(text: str) -> list[str]:
    runs: list[tuple[str, list[str]]] = []
    for line in text.splitlines():
        # threadtime lines read `MM-DD HH:MM:SS.mmm  PID  TID LEVEL TAG: message`.
        fields = line.split(maxsplit=3)
        pid = fields[2] if len(fields) > 2 else ""
        if runs and runs[-1][0] == pid:
            runs[-1][1].append(line)
        else:
            runs.append((pid, [line]))
    return [
        "\n".join(lines) for _, lines in runs if any(BUNDLE in line for line in lines)
    ]


def install_android(apk: Path) -> None:
    adb_checked("install", "--no-streaming", "-r", str(apk))


@contextmanager
def locked_rotation() -> Iterator[None]:
    """Start in the emulator's natural orientation and restore its settings on exit."""
    settings = ("accelerometer_rotation", "user_rotation")
    previous = {
        name: adb_checked("shell", "settings", "get", "system", name)
        for name in settings
    }
    try:
        adb_checked("shell", "settings", "put", "system", "accelerometer_rotation", "0")
        set_rotation("0")
        yield
    finally:
        for name in reversed(settings):
            value = previous[name]
            if value == "null":
                adb_checked("shell", "settings", "delete", "system", name)
            else:
                adb_checked("shell", "settings", "put", "system", name, value)


def set_rotation(rotation: str) -> None:
    adb_checked("shell", "settings", "put", "system", "user_rotation", rotation)


def last_frame_callback(pid: str) -> tuple[int, int]:
    """The debug host logs each callback's serial and wake, even when Rust draws nothing."""
    trace = adb_checked(
        "logcat", "-d", "--pid", pid, "-v", "raw", "-s", "VellumFrames:D"
    )
    for line in reversed(trace.splitlines()):
        fields = line.split()
        if len(fields) == 2:
            return int(fields[0]), int(fields[1])
    return 0, 0


def android_input_focused() -> bool:
    # Android can resume and draw the activity before its window receives input focus.
    state = adb_checked("shell", "dumpsys", "input")
    focused = state.partition("\n  FocusedWindows:\n")[2].partition(
        "\n  FocusRequests:"
    )[0]
    return f"{BUNDLE}/{BUNDLE}.MainActivity" in focused


def android_touch_smoke(
    read: Callable[[], str | None],
    errors: Callable[[], str],
    label: str,
) -> tuple[str | None, list[str]]:
    pid: str = adb("shell", "pidof", BUNDLE).stdout.strip()
    if not pid:
        return read(), [errors() or "the Android host did not start"]

    def alive() -> bool:
        return adb("shell", "pidof", BUNDLE).stdout.strip() == pid

    log = wait_for_log(read, alive, errors, label, event="first_shown_ms")
    if log is None:
        return None, ["the first frame was never shown"]
    deadline = time.monotonic() + REPLAY_LIMIT_S
    while not android_input_focused():
        if not alive() or errors() or time.monotonic() >= deadline:
            return read(), [errors() or "the Android window never received input focus"]
        time.sleep(1)

    surface = logged_inputs(lines(log), "surface")[-1]
    original = (surface["width"], surface["height"])
    # The emulator's status bar can extend below y=100.
    tap_y = max(100, round((surface["top"] + 32) * surface["scale"]))
    adb_checked("shell", "input", "tap", "100", str(tap_y))
    adb_checked("shell", "input", "swipe", "100", "300", "200", "300", "500")
    adb_checked("shell", "input", "keyevent", "KEYCODE_BACK")
    activities = adb_checked("shell", "dumpsys", "activity", "activities")
    if not alive() or not any(
        "topResumedActivity" in line and ACTIVITY in line
        for line in activities.splitlines()
    ):
        return log, ["Back took the activity out of the foreground"]

    set_rotation("1")
    swapped = (original[1], original[0])
    if (
        wait_for_log(
            read,
            alive,
            errors,
            label,
            event="rotated surface",
            ready=lambda parsed: swapped in surface_sizes(parsed),
        )
        is None
    ):
        return read(), ["the surface did not rotate"]

    set_rotation("0")
    log = wait_for_log(
        read,
        alive,
        errors,
        label,
        event="replay summary and restored surface",
        ready=lambda parsed: rotated_and_returned(parsed, original)
        and any("summary" in line for line in parsed),
    )
    if log is None:
        return read(), [
            "the replay or return to the original orientation did not finish"
        ]

    adb_checked(
        "shell",
        "run-as",
        BUNDLE,
        "am",
        "broadcast",
        "--user",
        "0",
        "-a",
        f"{BUNDLE}.TEST",
        "-p",
        BUNDLE,
        "--es",
        "what",
        "three-finger-hold",
    )
    if (
        wait_for_log(
            read,
            alive,
            errors,
            label,
            event="open_console after three-finger hold",
            ready=lambda parsed: any(
                "open_console" in line.get("input", {}) for line in parsed
            ),
        )
        is None
    ):
        return read(), ["the three-finger hold did not open the console"]

    deadline = time.monotonic() + REPLAY_LIMIT_S
    while time.monotonic() < deadline and alive():
        callback, wake = last_frame_callback(pid)
        if wake == -1:
            time.sleep(2)
            end, _ = last_frame_callback(pid)
            log = read()
            faults = android_touch_faults(log or "", original, callback, end)
            reported = errors()
            if reported or not alive():
                faults.append(reported or "the app stopped during the idle check")
            return log, faults
        time.sleep(1)
    return read(), ["the host did not become idle"]


def checked(
    run: Callable[[argparse.Namespace], int],
) -> Callable[[argparse.Namespace], int]:
    """`run`, with a build or tool that cannot run reported as `deps.CANNOT_RUN`."""

    def wrapped(args: argparse.Namespace) -> int:
        try:
            return run(args)
        except SystemExit as error:
            if isinstance(error.code, str):
                print(error.code, file=sys.stderr)
                return deps.CANNOT_RUN
            raise

    return wrapped


def _later(module: str, name: str) -> Any:
    """`name` of the sibling `module`, looked up when called: those modules import this one."""

    def call(*args: Any) -> Any:
        return getattr(importlib.import_module(f".{module}", __package__), name)(*args)

    return call


COMMANDS: tuple[Command, ...] = (
    Command(
        "ios-smoke",
        "replays a recording in the app's iOS host in the headless Simulator, and saves the screen",
        (
            (
                "just client ios-smoke --touch",
                "touch, rotate and idle a live game through a UI test",
            ),
            (
                "just client ios-smoke --lifecycle",
                "suspend and resume a replay, trim memory and exercise platform requests",
            ),
        ),
        checked(_later("ios_smoke", "run_ios_smoke")),
        _later("ios_smoke", "ios_smoke_arguments"),
    ),
    Command(
        "android-smoke",
        "replays a recording in the app's Android host in a headless emulator, on Vulkan or GLES",
        (
            (
                "just client android-smoke --touch",
                "replay verbs-zones on Vulkan and check touch, Back, rotation and idle",
            ),
            (
                "just client android-smoke --lifecycle --gles",
                "check Android lifecycle and requests on OpenGL ES 3.0",
            ),
        ),
        checked(_later("android_smoke", "run_android_smoke")),
        _later("android_smoke", "android_smoke_arguments"),
    ),
    Command(
        "phone-search",
        "plays a live game against mcts-hidden on Android and, on macOS, iOS, and compares late"
        " frames while the AI searched and while it did not",
        (
            ("just client phone-search", "iOS on macOS, then Android on Vulkan"),
            (
                "just client phone-search --gles",
                "also run Android on OpenGL ES 3.0",
            ),
        ),
        checked(_later("phone_search", "run_phone_search")),
        _later("phone_search", "phone_search_arguments"),
    ),
    Command(
        "ios-device",
        "installs the app's iOS host on the paired iPhone and replays two recordings, when asked",
        (
            ("just client ios-device", "a person's run, which needs no flag"),
            (
                "just client ios-device --ota",
                "serve an install page to the iPhone over Tailscale until stopped",
            ),
        ),
        checked(run_ios_device),
        ios_device_arguments,
    ),
)
