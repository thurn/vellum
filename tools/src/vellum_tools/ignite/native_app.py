"""List and run the native desktop smokes and build-only phone checks."""

from __future__ import annotations

import subprocess
import sys
from collections.abc import Callable, Iterator
from functools import partial

from ..client import app, phone_build, swap_check
from . import Listed, Result, listed, report

RECOVERY_CHECKS: dict[str, bool] = {
    "native-app:recovery-reload": False,
    "native-app:frame-hang": True,
}
CHECKS: dict[str, tuple[str, ...]] = {
    "native-app": ("native-app:smoke",) + tuple(RECOVERY_CHECKS),
    "client-windows-smoke": ("client-windows-smoke:smoke",),
    "native-swap": ("native-swap:swap",),
    "client-windows-swap": ("client-windows-swap:swap",),
    "native-package": ("native-package:package",),
    "client-windows-package": ("client-windows-package:package",),
    "native-ios": ("native-ios:simulator-build",),
    "native-android": ("native-android:arm64-build",),
}
CHECK_ERRORS: tuple[type[BaseException], ...] = (
    OSError,
    RuntimeError,
    subprocess.SubprocessError,
    SystemExit,
)


def desktop() -> None:
    # The family needs the `client` product, whose shared build (`client_build.shared_build`) links the same
    # `vellum` binary with the libraries the client families already compiled. `app.build()`
    # names only `vellum_client`, which leaves out its dev-dependency on the hack crate that
    # unifies features, so it compiled about 250 crates a second time with other features.
    if app.smoke(no_build=True) != 0:
        raise RuntimeError("native desktop smoke failed")


def windows_smoke() -> None:
    if app.smoke(target="windows") != 0:
        raise RuntimeError("Windows desktop smoke under Wine failed")


def package() -> None:
    # Imported here so that only the two package families declare the packers as inputs.
    from ..client import package_check

    package_check.macos()


def windows_package() -> None:
    from ..client import package_check

    package_check.windows()


def swap() -> None:
    swap_check.run()


def windows_swap() -> None:
    # Imported here so that only this family declares the cross-build module as an input.
    from ..client import swap_windows

    swap_windows.run()


def ios() -> None:
    bundle = phone_build.ios_app(
        phone_build.IOS_SIMULATOR,
        release=False,
        sign=False,
        library_config=phone_build.CHECK_PROFILE_CONFIG,
    )
    if not (bundle / "Vellum").is_file():
        raise RuntimeError(f"iOS built no executable in {bundle}")


def android() -> None:
    apk = phone_build.android_apk(library_config=phone_build.CHECK_PROFILE_CONFIG)
    if not apk.is_file():
        raise RuntimeError(f"Android built no APK at {apk}")


RUN: dict[str, Callable[[], None]] = {
    "native-app": desktop,
    "client-windows-smoke": windows_smoke,
    "native-swap": swap,
    "client-windows-swap": windows_swap,
    "native-package": package,
    "client-windows-package": windows_package,
    "native-ios": ios,
    "native-android": android,
}


def run_check(check: str, action: Callable[[], int | None]) -> Result:
    try:
        status = action()
    except CHECK_ERRORS as error:
        return Result(check, "fail", str(error))
    if status:
        return Result(check, "fail", f"smoke exited with status {status}")
    return Result(check, "pass")


def recovery_results(checks: list[str]) -> Iterator[Result]:
    # The other families don't use the recovery helper or declare it as an input.
    from ..client import recovery_smoke

    try:
        library = recovery_smoke.build_recovery_smoke()
    except CHECK_ERRORS as error:
        for check in checks:
            yield Result(check, "fail", str(error))
        return
    for check in checks:
        yield run_check(
            check,
            partial(
                recovery_smoke.smoke_recovery_reload,
                frame_hang=RECOVERY_CHECKS[check],
                library=library,
            ),
        )


def main(argv: list[str]) -> int:
    match argv:
        case ["list", family] if family in CHECKS:
            listed(Listed(check) for check in CHECKS[family])
            return 0
        case ["run", family, *checks] if (
            checks
            and family in CHECKS
            and all(check in CHECKS[family] for check in checks)
        ):
            recovery = [check for check in checks if check in RECOVERY_CHECKS]
            results = [
                run_check(check, RUN[family])
                for check in checks
                if check not in RECOVERY_CHECKS
            ]
            if recovery:
                results.extend(recovery_results(recovery))
            report(results)
            return int(any(result.outcome == "fail" for result in results))
        case _:
            print(
                "usage: native_app (list FAMILY | run FAMILY CHECK [CHECK ...])",
                file=sys.stderr,
            )
            return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
