"""Headless Android emulator smoke runs (`just android-smoke`)."""

from __future__ import annotations

import argparse
import posixpath
import subprocess
import time
from contextlib import nullcontext

from .. import system
from . import android_lifecycle, paths, recovery_smoke
from .phone import (
    ACTIVITY,
    BUNDLE,
    ERRORS,
    FIXTURE,
    LIBRARY_LOG,
    REPLAY_LIMIT_S,
    SERIAL,
    adb,
    adb_binary,
    adb_checked,
    android_apk,
    android_touch_smoke,
    app_crashes,
    finish,
    install_android,
    lifecycle_faults,
    lines,
    locked_rotation,
    out_dir,
    run_name,
    start_emulator,
    wait_for_log,
    write_fixtures,
)


def android_smoke_arguments(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--fixture", default=FIXTURE, help="the recording to replay")
    scenario = parser.add_mutually_exclusive_group()
    scenario.add_argument(
        "--touch",
        action="store_true",
        help="send touch and Back input, rotate the surface, and verify that frames stop when idle",
    )
    scenario.add_argument(
        "--lifecycle",
        action="store_true",
        help="suspend with Home, resume on a new surface, and check low memory and platform requests",
    )
    scenario.add_argument(
        "--recovery",
        action="store_true",
        help="place a recovery.json marker and verify the app opens in recovery mode with console open",
    )
    parser.add_argument(
        "--gles",
        action="store_true",
        help="boot the emulator without Vulkan, so wgpu draws with OpenGL ES 3.0",
    )


def missing_glyph_faults(log: str | None) -> list[str]:
    """A fault when the summary says the text still lacked glyphs. The glyph atlas is how life
    totals, buttons and badges get their text, so a run that ends with glyphs missing drew the
    table without them. The app waits for its glyph worker before it writes the summary (the
    emulator's software renderer is slow enough that the worker can still be running when the
    recording ends), so glyphs missing there were never delivered. Card scans are not checked:
    the emulator has no network access to Scryfall, so its cards are always Vellum's frame.
    """
    summary = next(
        (line["summary"] for line in lines(log or "") if "summary" in line), {}
    )
    missing = summary.get("missing_glyphs", 0)
    if not missing:
        return []
    return [
        f"the last frame lacked {missing} glyphs, so text such as the life totals was not"
        " drawn: the host is not delivering its glyph pages"
    ]


def run_android_smoke(args: argparse.Namespace) -> int:
    label = (
        "android-smoke"
        + (" --touch" if args.touch else "")
        + (" --lifecycle" if args.lifecycle else "")
        + (" --recovery" if args.recovery else "")
        + (" --gles" if args.gles else "")
    )
    run = out_dir("phone") / f"{run_name()}-android{'-gles' if args.gles else ''}"
    run.mkdir()
    fixture = None if args.recovery else write_fixtures((args.fixture,), run)[0]
    with system.file_lock(paths.cache() / "android-phone.lock"):
        apk = android_apk()
        if adb("get-state").stdout.strip() == "device":
            # A run that was killed left its emulator behind, booted with options this run
            # may not want.
            adb("emu", "kill")
            time.sleep(5)
        emulator = start_emulator(args.gles)
        try:
            install_android(apk)
            shell: list[str] = ["shell", "run-as", BUNDLE, "sh", "-c"]
            adb(
                *shell,
                f"'mkdir -p files && rm -f files/*.jsonl files/{ERRORS} files/{LIBRARY_LOG} files/host.log files/recovery.json'",
            )
            if args.recovery:
                marker = run / "recovery.json"
                marker.write_text(recovery_smoke.RECOVERY_MARKER_JSON, encoding="utf-8")
                adb(*shell, "'cat > files/recovery.json'", stdin=marker)
            else:
                assert fixture is not None
                # The app reads `files/<name>.json`, and a name may hold a folder.
                copied = f"files/{args.fixture}.json"
                adb(
                    *shell,
                    f"'mkdir -p {posixpath.dirname(copied)} && cat > {copied}'",
                    stdin=fixture,
                )

            def read() -> str | None:
                text = adb(*shell, "'cat files/*.jsonl 2>/dev/null'").stdout
                return text or None

            def alive() -> bool:
                return bool(adb("shell", "pidof", BUNDLE).stdout.strip())

            def errors() -> str:
                # wgpu's warnings only count beside an error, which alone stops the app.
                both = f"files/{ERRORS} files/{LIBRARY_LOG}"
                text = adb(
                    *shell, f"'test -s files/{ERRORS} && cat {both} 2>/dev/null'"
                ).stdout
                if args.lifecycle and not text:
                    text = adb(
                        *shell,
                        f"""'grep "^[^ ]* ERROR " files/{LIBRARY_LOG} 2>/dev/null'""",
                    ).stdout
                crash = app_crashes()
                events = adb("logcat", "-d", "-b", "events", "-s", "am_anr:I").stdout
                anr = "\n".join(line for line in events.splitlines() if BUNDLE in line)
                # The head of a crash holds the signal, the abort message and the top frames.
                return "\n".join(part for part in (text, crash[:4000], anr) if part)

            system.ignite_step("Replaying")
            with locked_rotation() if args.touch else nullcontext():
                adb_checked(
                    *["shell", "am", "start", "-W", "-S", "-n", ACTIVITY],
                    *([] if args.recovery else ["--es", "fixture", args.fixture]),
                    *(["--ez", "traceFrames", "true"] if args.touch else []),
                )
                if args.touch:
                    log, faults = android_touch_smoke(read, errors, label)
                elif args.lifecycle:
                    log, faults = android_lifecycle.exercise(read, errors, label)
                elif args.recovery:
                    log = wait_for_log(
                        read,
                        alive,
                        errors,
                        label,
                        event="recovery",
                        ready=recovery_smoke.recovery_console_open,
                    )
                    faults = []
                else:
                    log, faults = wait_for_log(read, alive, errors, label), []
            png = run / "screen.png"
            png.write_bytes(
                subprocess.run(
                    [
                        *[str(adb_binary())],
                        *["-s", SERIAL, "exec-out", "screencap", "-p"],
                    ],
                    capture_output=True,
                    check=False,
                ).stdout
            )
            if args.lifecycle:
                if not faults:
                    fault = android_lifecycle.request("open-url")
                    if fault:
                        faults.append(fault)
                    log = read()
                host = android_lifecycle.host_log()
                (run / "host.log").write_text(host, encoding="utf-8")
                faults.extend(lifecycle_faults(log or "", host))
                if reported := errors():
                    faults.append(reported)
                library_log = adb(*shell, f"'cat files/{LIBRARY_LOG}'").stdout
                (run / LIBRARY_LOG).write_text(library_log, encoding="utf-8")
        finally:
            adb("emu", "kill")
            emulator.wait(timeout=REPLAY_LIMIT_S)
    if not (args.touch or args.lifecycle or args.recovery):
        faults.extend(missing_glyph_faults(log))
    if args.recovery and not faults:
        return recovery_smoke.finish_recovery_smoke(label, log, png)
    if faults:
        if log is not None:
            png.with_suffix(".jsonl").write_text(log, encoding="utf-8")
        for fault in faults:
            print(f"{label}: FAILED: {fault}")
        print(f"{label}: screen {png}")
        return 1
    return finish(label, log, png)
