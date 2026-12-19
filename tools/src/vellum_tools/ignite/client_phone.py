"""Lists and runs the `client-phone-clippy` family in ignite/checks/client.toml.

Its two checks run clippy over `vellum_client`'s library for the device targets that the iOS
and Android hosts link. Code under
`#[cfg(target_os = "ios")]`, `#[cfg(target_os = "android")]` or a `cfg` that leaves the phones
out compiles only for those targets, so `client-clippy` on the host never sees it: an import used
only on desktop is an unused import on a phone, and the workspace denies every warning.

`python -m vellum_tools.ignite.client_phone client-phone-clippy list` prints the checks,
`... build` compiles both targets for the `client-phone-clippy` product, so that a build tree
receives the units from a donor tree, and
`python -m vellum_tools.ignite.client_phone client-phone-clippy run <check>...` runs those named.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from .. import android_sdk, paths
from ..client import paths as client_paths
from . import RESULTS_ENV, Listed, Result, listed, report


@dataclass(frozen=True)
class Phone:
    check: str
    target: str
    # Lints allowed for this target alone, each because clippy is wrong about it there.
    allowed: tuple[str, ...] = ()


FAMILY = "client-phone-clippy"

PHONES: tuple[Phone, ...] = (
    Phone(f"{FAMILY}:aarch64-apple-ios", "aarch64-apple-ios"),
    Phone(
        f"{FAMILY}:{android_sdk.TARGET}",
        android_sdk.TARGET,
        # Clippy 1.98 flags every `thread_local!` on Android, including those whose
        # initializers are already `const { ... }`, and points into the standard library's
        # macro. Android's thread-local storage is emulated, so the macro expands to code the
        # lint does not recognize.
        ("clippy::missing_const_for_thread_local",),
    ),
)

# The family's own target directory, relative to `client/`. In `target/clippy` it would hold
# Cargo's lock while `client-clippy` waits. The two targets share it, so they reuse the host's
# build scripts and proc macros.
TARGET_DIR = "target/phone-clippy"


def command(phone: Phone) -> list[str]:
    """Clippy over the library the phone hosts link, with lints capped at warnings. As in
    `CLIENT_CLIPPY` in rust.py, the cap lets Cargo keep each unit's result and replay its
    warnings on the next run, instead of compiling a failed crate again. The rustflags key
    names the target so that build scripts and proc macros, which run on the host, keep no
    flags of their own. Cargo passes these flags after the workspace's `[lints]`, so an `-A`
    here overrides the workspace's level."""
    target = phone.target
    flags = ["--cap-lints=warn", *(f"-A{lint}" for lint in phone.allowed)]
    return [
        *["cargo", "clippy", "--locked", "-p", "vellum_client", "--lib"],
        *["--target", target],
        *paths.own_target_args(Path(TARGET_DIR)),
        *["--config", f"target.{target}.rustflags={json.dumps(flags)}"],
        *["--config", "profile.dev.debug=0"],
        "--message-format=json",
    ]


def environment(target: str) -> Mapping[str, str] | str:
    """The environment for the build, or why this machine cannot run it. Build scripts
    (`ring`, and the C++ texture encoders of `ctt`) compile C and C++ for the target, so
    Android needs the NDK's compilers, which `just mobile-setup` installs."""
    if target != android_sdk.TARGET:
        return {}
    if not android_sdk.ndk_tools().is_dir():
        return f"no Android NDK at {android_sdk.ndk_tools()} (run `just mobile-setup`)"
    return android_sdk.native_env(target)


def results(phone: Phone, output: str, returncode: int, stderr: str) -> Result:
    """Any warning or error in any package fails the check. A pass needs Cargo's own
    report of a successful build."""
    found: list[dict[str, object]] = []
    finished = False
    for line in output.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        if not isinstance(message, dict):
            continue
        message = cast(dict[str, object], message)
        if message.get("reason") == "build-finished":
            finished = message.get("success") is True
        elif message.get("reason") == "compiler-message":
            body = cast(dict[str, object], message.get("message") or {})
            if body.get("level") in ("warning", "error"):
                found.append(body)
    if found:
        # rustc names the workspace's files relative to its root, the repository. A span in a
        # macro of the standard library has an absolute path, so the first relative one is
        # where the fault is.
        primary = next(
            (
                span
                for body in found
                for span in cast(list[dict[str, object]], body.get("spans") or [])
                if span.get("is_primary")
                and not str(span.get("file_name", "")).startswith("/")
            ),
            None,
        )
        at = f"{primary['file_name']}:{primary['line_start']}" if primary else ""
        rendered = "\n".join(
            str(d.get("rendered") or d.get("message")).rstrip() for d in found
        )
        return Result(phone.check, "fail", f"for {phone.target}:\n{rendered}", at)
    if returncode == 0 and finished:
        return Result(phone.check, "pass")
    # A build script that failed reports no compiler message; its output is on stderr.
    return Result(
        phone.check,
        "fail",
        f"cargo clippy for {phone.target} exited with status {returncode}:\n"
        + stderr[-4000:],
    )


def cannot_run(check: str, why: str) -> None:
    """Records that this machine cannot run `check`. `report` writes no `reason`, and Ignite
    reads `cannot-run` as a missing tool rather than a fault in the change."""
    print(f"cannot-run: {why}", file=sys.stderr)
    line = {"check": check, "outcome": "incomplete", "reason": "cannot-run"}
    line["message"] = why
    target = os.environ.get(RESULTS_ENV)
    if target:
        with Path(target).open("a", encoding="utf-8") as out:
            out.write(json.dumps(line) + "\n")
    else:
        print(json.dumps(line), flush=True)


def build() -> int:
    """Compiles each target this machine can build, for the product that the family needs.
    Clippy's verdict is the check's to report, so a lint or a failed build is not this step's
    failure: the product keeps whatever units compiled. A machine that cannot build a target
    skips it, as `run` reports that as `cannot-run`."""
    for phone in PHONES:
        env = environment(phone.target)
        if isinstance(env, str):
            continue
        subprocess.run(
            command(phone),
            cwd=client_paths.WORKSPACE,
            env=dict(env) or None,
            stdout=subprocess.DEVNULL,
            check=False,
        )
    return 0


def run(phone: Phone) -> bool:
    """Runs one check and reports it. True when it failed."""
    env = environment(phone.target)
    if isinstance(env, str):
        cannot_run(phone.check, env)
        return False
    done = subprocess.run(
        command(phone),
        cwd=client_paths.WORKSPACE,
        env=dict(env) or None,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        errors="replace",
        check=False,
    )
    sys.stderr.write(done.stderr)
    result = results(phone, done.stdout, done.returncode, done.stderr)
    report([result])
    return result.outcome == "fail"


def main(args: list[str]) -> int:
    match args:
        case [family, "list"] if family == FAMILY:
            listed(Listed(phone.check) for phone in PHONES)
            return 0
        case [family, "build"] if family == FAMILY:
            return build()
        case [family, "run", *checks] if family == FAMILY:
            failed = [run(phone) for phone in PHONES if phone.check in checks]
            return int(any(failed))
        case _:
            print(
                f"usage: client_phone {FAMILY} list | {FAMILY} build | {FAMILY} run <check>...",
                file=sys.stderr,
            )
            return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
