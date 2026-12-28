"""Lists and runs the `client-phone-clippy` family in ignite/checks/client.toml.

Its two checks run clippy over `vellum_client`'s library for the device targets that the iOS
and Android hosts link. Code under
`#[cfg(target_os = "ios")]`, `#[cfg(target_os = "android")]` or a `cfg` that leaves the phones
out compiles only for those targets, so `client-clippy` on the host never sees it: an import used
only on desktop is an unused import on a phone, and the workspace denies every warning.

Each target's diagnostics are saved in the target directory, keyed by the content of
`KEY_PATHS`, so candidates that leave those files alone, such as the others in a release train,
compile nothing again.

`python -m vellum_tools.ignite.client_phone client-phone-clippy list` prints the checks,
`... build` compiles both targets for the `client-phone-clippy` product, so that a build tree
receives the units from a donor tree, and
`python -m vellum_tools.ignite.client_phone client-phone-clippy run <check>...` runs those named.
"""

from __future__ import annotations

import hashlib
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
# Cached JSON diagnostics written inside `TARGET_DIR`, so a later `build()` or `run()` avoids
# another `cargo clippy` invocation when the inputs, command and target environment are unchanged.
DIAGNOSTICS_DIR = "ignite-diagnostics"
DIAGNOSTICS_VERSION = 2
MAX_STORED_STDERR = 64_000
# Git pathspecs, relative to the repository, of everything a phone build of `vellum_client` can
# read. They cover the family's `inputs` in ignite/checks/client.toml; the three source
# directories stand for `crate-lib:vellum_client`, so some edits there rerun more than needed.
KEY_PATHS = (
    "client",
    "engine",
    "modules",
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    ".cargo/config.toml",
    "data/client/*.json",
    "data/client/effects",
    "data/client/profiles",
    "data/design-tokens.json",
    "data/ui-conventions.json",
    "data/ui-timing.json",
    "data/card-store.tsv",
    "data/catalogs.json",
    "data/set-groups.json",
    "data/deck-printings.csv",
    "data/fonts.json",
    "data/audio/manifest.json",
    "data/audio/loops.json",
    "data/save-breaks.json",
    "data/words",
    "tools/src/vellum_tools/__init__.py",
    "tools/src/vellum_tools/android_sdk.py",
    "tools/src/vellum_tools/paths.py",
    "tools/src/vellum_tools/client/__init__.py",
    "tools/src/vellum_tools/client/paths.py",
    "tools/src/vellum_tools/ignite/__init__.py",
    "tools/src/vellum_tools/ignite/client_phone.py",
)


def command(phone: Phone) -> list[str]:
    """Clippy over the library the phone hosts link, with lints capped at warnings. As in
    `client_clippy` in rust.py, the cap lets Cargo keep each unit's result and replay its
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


def has_std(target: str) -> bool:
    """Whether the toolchain that rust-toolchain.toml pins has the standard library for
    `target`. A new pin installs only the targets that file lists, so a machine can move to
    it without the phone targets. A `rustc` that gives no answer is left for Cargo to report.
    """
    done = subprocess.run(
        ["rustc", "--print", "target-libdir", "--target", target],
        cwd=client_paths.WORKSPACE,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        text=True,
        check=False,
    )
    return done.returncode != 0 or Path(done.stdout.strip()).is_dir()


def environment(target: str) -> Mapping[str, str] | str:
    """The environment for the build, or why this machine cannot run it. Build scripts
    (`ring`, and the C++ texture encoders of `ctt`) compile C and C++ for the target, so
    Android needs the NDK's compilers, which `just mobile-setup` installs."""
    if not has_std(target):
        return f"no Rust standard library for {target} (run `just mobile-setup`)"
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


def diagnostics_path(phone: Phone) -> Path:
    """Path to the cached diagnostics JSON written by `build()` for `phone`."""
    return (
        client_paths.WORKSPACE / TARGET_DIR / DIAGNOSTICS_DIR / f"{phone.target}.json"
    )


def _relevant_messages(output: str) -> str:
    """Keep only Cargo's `build-finished` and warning/error `compiler-message` lines."""
    kept: list[str] = []
    for line in output.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        if not isinstance(message, dict):
            continue
        message = cast(dict[str, object], message)
        reason = message.get("reason")
        if reason == "build-finished":
            kept.append(line)
        elif reason == "compiler-message":
            body = cast(dict[str, object], message.get("message") or {})
            if body.get("level") in ("warning", "error"):
                kept.append(line)
    return "\n".join(kept)


def _hash_file(digest: hashlib._Hash, path: Path) -> None:
    with path.open("rb") as handle:
        while chunk := handle.read(65_536):
            digest.update(chunk)


def _git(*args: str) -> bytes | None:
    """The output of `git` at the repository's root, or `None` when it fails."""
    try:
        done = subprocess.run(
            ["git", *args],
            cwd=client_paths.WORKSPACE.parent,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            check=False,
        )
    except OSError:
        return None
    return done.stdout if done.returncode == 0 else None


def _head() -> str:
    return (_git("rev-parse", "HEAD") or b"").decode().strip()


def _cache_key(phone: Phone, env: Mapping[str, str]) -> str | None:
    """Digest of the files of `KEY_PATHS` (the index, then working-tree changes), command flags,
    and target environment. The commit is left out, so it does not change the key.

    Returns `None` if the workspace is not a readable git checkout, which disables reuse.
    """
    root = client_paths.WORKSPACE.parent
    index_entries = _git("ls-files", "-s", "-z", "--", *KEY_PATHS)
    status = _git(
        "status",
        "--porcelain=v1",
        "-z",
        "-uall",
        "--",
        *KEY_PATHS,
        f":(exclude)client/{TARGET_DIR}",
    )
    if index_entries is None or status is None:
        return None

    digest = hashlib.sha256()
    digest.update(f"v{DIAGNOSTICS_VERSION}\0".encode())
    digest.update(index_entries + b"\0")
    digest.update(json.dumps(command(phone)).encode() + b"\0")
    digest.update(json.dumps(sorted(env.items())).encode() + b"\0")
    for name in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTUP_TOOLCHAIN"):
        value = os.environ.get(name)
        digest.update(f"{name}={value or ''}\0".encode())

    entries = status.split(b"\0")
    index = 0
    while index < len(entries):
        entry = entries[index]
        index += 1
        if not entry:
            continue
        xy = entry[:2]
        path_bytes = entry[3:]
        digest.update(xy + b"\0" + path_bytes + b"\0")
        if xy[:1] in (b"R", b"C") and index < len(entries):
            digest.update(entries[index] + b"\0")
            index += 1
        file_path = root / os.fsdecode(path_bytes)
        if file_path.is_symlink():
            digest.update(b"link\0" + os.fsencode(os.readlink(file_path)) + b"\0")
        elif file_path.is_file():
            digest.update(b"file\0")
            _hash_file(digest, file_path)
            digest.update(b"\0")
        elif file_path.is_dir():
            digest.update(b"dir\0")
        else:
            digest.update(b"missing\0")
    return digest.hexdigest()


def _save_diagnostics(
    phone: Phone, key: str, stdout: str, returncode: int, stderr: str
) -> None:
    path = diagnostics_path(phone)
    path.parent.mkdir(parents=True, exist_ok=True)
    record = {
        "version": DIAGNOSTICS_VERSION,
        "key": key,
        "head": _head(),
        "stdout": _relevant_messages(stdout),
        "returncode": returncode,
        "stderr": stderr[-MAX_STORED_STDERR:],
    }
    tmp = path.with_suffix(f".{os.getpid()}.tmp")
    tmp.write_text(json.dumps(record), encoding="utf-8")
    tmp.replace(path)


def _load_diagnostics(
    phone: Phone, env: Mapping[str, str]
) -> tuple[str, int, str] | None:
    path = diagnostics_path(phone)
    if not path.is_file():
        return None
    key = _cache_key(phone, env)
    if key is None:
        return None
    try:
        record = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return None
    if (
        not isinstance(record, dict)
        or record.get("version") != DIAGNOSTICS_VERSION
        or record.get("key") != key
    ):
        return None
    stdout = record.get("stdout")
    returncode = record.get("returncode")
    stderr = record.get("stderr")
    if (
        not isinstance(stdout, str)
        or not isinstance(returncode, int)
        or isinstance(returncode, bool)
        or not isinstance(stderr, str)
    ):
        return None
    # A failed build can be the machine's fault (a full disk, a killed compiler), so it is
    # replayed only at the commit that saw it.
    if returncode != 0 and record.get("head") != _head():
        return None
    return stdout, returncode, stderr


def diagnostics(phone: Phone, env: Mapping[str, str]) -> tuple[str, int, str]:
    """Cargo's output, status and stderr for `phone`: saved ones when the inputs match, and
    otherwise from a `cargo clippy` run, which is then saved. Says on stderr which it was.
    """
    cached = _load_diagnostics(phone, env)
    if cached is not None:
        print(f"{phone.target}: inputs unchanged, reusing clippy", file=sys.stderr)
        return cached
    built = client_paths.WORKSPACE / TARGET_DIR / phone.target
    state = "warm" if built.is_dir() else "cold"
    print(f"{phone.target}: {state} clippy build", file=sys.stderr, flush=True)
    key = _cache_key(phone, env)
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
    if key is not None:
        _save_diagnostics(phone, key, done.stdout, done.returncode, done.stderr)
    return done.stdout, done.returncode, done.stderr


def build() -> int:
    """Compiles each target this machine can build, for the product that the family needs.
    Clippy's verdict is the check's to report, so a lint or a failed build is not this step's
    failure: the product keeps whatever units compiled and records each target's diagnostics
    so `run()` can reuse them when the inputs match. A machine that cannot build a target
    skips it, as `run` reports that as `cannot-run`."""
    for phone in PHONES:
        env = environment(phone.target)
        if not isinstance(env, str):
            diagnostics(phone, env)
    return 0


def run(phone: Phone) -> bool:
    """Runs one check and reports it. True when it failed."""
    env = environment(phone.target)
    if isinstance(env, str):
        cannot_run(phone.check, env)
        return False
    stdout, returncode, stderr = diagnostics(phone, env)
    result = results(phone, stdout, returncode, stderr)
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
