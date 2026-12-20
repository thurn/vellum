"""Run the touch or native text entry UI tests in the headless iOS Simulator."""

from __future__ import annotations

import subprocess
import time
from pathlib import Path

from .. import mobile_sdk as mobile
from .. import paths as repo_paths, system
from . import phone
from .phone_log import ios_touch_faults, lines

# How long the UI test may run before it counts as hung.
UI_TEST_LIMIT_S = 600
TEXT_ENTRY_PROFILE = Path("profiles/ios-text-entry-smoke")
JOURNAL = Path("logs/vellum.jsonl")


def run_ios_touch(*, text_entry: bool = False) -> int:
    """Build the app and UI test runner and verify the selected inputs."""
    label = "ios-smoke --text-entry" if text_entry else "ios-smoke --touch"
    test_class = "TextFields" if text_entry else "Touches"
    bundle = phone.ios_app("iphonesimulator", release=False, sign=False, tests=True)
    products = bundle.parent.parent
    xctestrun = next(products.glob("Vellum_*.xctestrun"), None)
    if xctestrun is None:
        raise SystemExit(f"xcodebuild wrote no .xctestrun in {products}")
    run_kind = "text-entry" if text_entry else "touch"
    run = phone.out_dir("phone") / f"{phone.run_name()}-ios-{run_kind}"
    run.mkdir()
    text_entry_counts: tuple[int, int] | None = None
    with system.file_lock(repo_paths.cache_root() / "ios-smoke.lock"):
        udid, booted = mobile.simulator()
        mobile.boot(udid)
        try:
            mobile.install(udid, bundle)
            container = mobile.run(
                "xcrun", "simctl", "get_app_container", udid, phone.BUNDLE, "data"
            )
            documents: Path = Path(container.stdout.strip()) / "Documents"
            documents.mkdir(parents=True, exist_ok=True)
            for old in [
                *documents.glob("*.jsonl"),
                documents / phone.ERRORS,
                documents / phone.LIBRARY_LOG,
            ]:
                old.unlink(missing_ok=True)
            if text_entry:
                (documents / TEXT_ENTRY_PROFILE / JOURNAL).unlink(missing_ok=True)
            started = time.monotonic()
            try:
                tested = subprocess.run(
                    [
                        *["xcodebuild", "-quiet", "test-without-building"],
                        *["-xctestrun", str(xctestrun)],
                        *["-destination", f"id={udid}"],
                        *["-resultBundlePath", str(run / "result.xcresult")],
                        *["-parallel-testing-enabled", "NO"],
                        f"-only-testing:VellumUITests/{test_class}",
                    ],
                    check=False,
                    timeout=UI_TEST_LIMIT_S,
                ).returncode
            except subprocess.TimeoutExpired:
                print(f"{label}: FAILED: the UI test ran {UI_TEST_LIMIT_S} s")
                return 1
            print(f"{label}: UI test ran in {time.monotonic() - started:.0f} s")
            # The test runner installs the app again, which moves its data folder.
            container = mobile.run(
                "xcrun", "simctl", "get_app_container", udid, phone.BUNDLE, "data"
            )
            documents = Path(container.stdout.strip()) / "Documents"
            logs = sorted(documents.glob("*.jsonl"))
            log = logs[-1].read_text(encoding="utf-8") if logs else ""
            if text_entry:
                profile = documents / TEXT_ENTRY_PROFILE
                journal = profile / JOURNAL
                notes = (
                    lines(journal.read_text(encoding="utf-8"))
                    if journal.exists()
                    else []
                )
                rejected = sum(
                    event.get("message") == "the session refused a command"
                    and event.get("data") == {"error": {"kind": "badInvite"}}
                    for event in notes
                )
                reports = sum(path.is_file() for path in (profile / "bugs").rglob("*"))
                text_entry_counts = rejected, reports
            errors = documents / phone.ERRORS
            if errors.exists():
                print(errors.read_text(encoding="utf-8"))
        finally:
            mobile.run("xcrun", "simctl", "terminate", udid, phone.BUNDLE)
            if not booted:
                mobile.run("xcrun", "simctl", "shutdown", udid)
    print(f"{label}: UI test result {run / 'result.xcresult'}")
    saved = run / "frames.jsonl"
    saved.write_text(log, encoding="utf-8")
    print(f"{label}: frame log {saved}")
    if tested != 0:
        print(f"{label}: FAILED: the UI test failed")
        return 1
    if text_entry_counts is not None:
        rejected, reports = text_entry_counts
        print(f"{label}: {rejected} invalid invite submissions, {reports} report files")
        if rejected != 1 or reports != 0:
            print(
                f"{label}: FAILED: expected one local invite rejection and zero report files"
            )
            return 1
        print(f"{label}: passed")
        return 0
    faults, idle = ios_touch_faults(lines(log))
    if idle is not None:
        print(f"{label}: {idle:.0f} ms without a frame when suspended")
    for fault in faults:
        print(f"{label}: FAILED: {fault}")
    if faults:
        return 1
    print(f"{label}: passed")
    return 0
