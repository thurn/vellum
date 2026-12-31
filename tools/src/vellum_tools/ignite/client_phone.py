"""Lists and runs the `client-phone-clippy` family in ignite/checks/client.toml.

Its two checks run clippy over `vellum_app`'s library for the device targets that the iOS
and Android hosts link. Code under
`#[cfg(target_os = "ios")]`, `#[cfg(target_os = "android")]` or a `cfg` that leaves the phones
out compiles only for those targets, so `client-clippy` on the host never sees it: an import used
only on desktop is an unused import on a phone, and the workspace denies every warning.

Each target's diagnostics are saved in the target directory, keyed by the content of
`KEY_PATHS`, so candidates that leave those files alone, such as the others in a release train,
compile nothing again.

`python -m vellum_tools.ignite.client_phone client-phone-clippy list` prints the checks,
`... build [target|check]...` compiles the requested targets (or both when none are named) for
the `client-phone-clippy` product, so that a build tree receives the units from a donor tree,
and `python -m vellum_tools.ignite.client_phone client-phone-clippy run <check>...` runs those
named.
"""

from __future__ import annotations

import hashlib
import json
import os
import subprocess
import sys
from collections.abc import Mapping, Sequence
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
DIAGNOSTICS_VERSION = 3
MAX_STORED_STDERR = 64_000
NON_LIB_DIRS = ("tests", "benches", "examples")
# Git pathspecs, relative to the repository, of the non-crate files a phone build of
# `vellum_app` can read. They cover the family's non-crate `inputs` in ignite/checks/client.toml;
# the crate inputs are resolved per target from Cargo's `vellum_app` library dependency closure
# (excluding `tests/`, `benches/`, `examples/` and unit test modules under `src/`).
KEY_PATHS = (
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    ".cargo/config.toml",
    "client/.cargo/config.toml",
    "engine/clippy.toml",
    "modules/clippy.toml",
    "data/client/audit.json",
    "data/client/badges.json",
    "data/client/card.json",
    "data/client/catch-up.json",
    "data/client/flat.json",
    "data/client/frame-rate.json",
    "data/client/hud.json",
    "data/client/input.json",
    "data/client/light.json",
    "data/client/lighting.json",
    "data/client/notices.json",
    "data/client/own.json",
    "data/client/pointer.json",
    "data/client/revealed.json",
    "data/client/shown.json",
    "data/client/slide.json",
    "data/client/tier-probe.json",
    "data/client/verbs.json",
    "data/client/effects",
    "data/client/mechanics",
    "data/client/profiles",
    "data/design-tokens.json",
    "data/ui-conventions.json",
    "data/ui-timing.json",
    "data/card-store.tsv",
    "data/catalogs.json",
    "data/set-groups.json",
    "data/supplements.json",
    "data/deck-printings.csv",
    "data/fonts.json",
    "data/modules.json",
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
        *["cargo", "clippy", "--locked", "-p", "vellum_app", "--lib"],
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


def _is_test_module(parts: list[str]) -> bool:
    """Match Ignite's `is_test_module` (`inputs_lib.rs`): `tests.rs`, `*_tests.rs`, or
    anything under a `tests` directory below `src/`."""
    return bool(parts) and (
        parts[-1] == "tests.rs"
        or parts[-1].endswith("_tests.rs")
        or "tests" in parts[:-1]
    )


def _is_ignored_package_path(rel_path: str, pkg_dirs: tuple[str, ...]) -> bool:
    """Whether `rel_path` is a test, benchmark, example, or unit-test-module file inside one
    of `pkg_dirs`, which `cargo clippy -p vellum_app --lib` never compiles."""
    for pkg_dir in pkg_dirs:
        prefix = f"{pkg_dir}/"
        if rel_path.startswith(prefix):
            below = rel_path[len(prefix) :].split("/")
            if below[0] in NON_LIB_DIRS:
                return True
            if below[0] == "src" and _is_test_module(below[1:]):
                return True
            return False
    return False


def _target_package_dirs(
    root: Path, target: str
) -> tuple[tuple[str, ...], bool] | None:
    """Workspace package directories compiled by `vellum_app --lib` for `target`, and whether
    to filter non-library/test-module files inside them.

    Returns `None` if Cargo cannot resolve the workspace, disabling cache reuse so clippy runs
    and reports the error. Falls back to top-level source directories when no `Cargo.toml`
    exists (minimal git-only fixtures).
    """
    if not (root / "Cargo.toml").is_file():
        return ("client", "engine", "modules"), False
    resolved_root = root.resolve()
    try:
        meta = subprocess.run(
            ["cargo", "metadata", "--no-deps", "--format-version", "1"],
            cwd=root,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            check=False,
        )
        if meta.returncode != 0:
            return None
        packages = json.loads(meta.stdout).get("packages", [])
        ws_dirs: dict[str, str] = {}
        for pkg in packages:
            manifest = Path(pkg["manifest_path"]).resolve()
            if manifest.parent.is_relative_to(resolved_root):
                ws_dirs[pkg["name"]] = manifest.parent.relative_to(
                    resolved_root
                ).as_posix()

        tree = subprocess.run(
            [
                "cargo",
                "tree",
                "--locked",
                "-p",
                "vellum_app",
                "--target",
                target,
                "--edges",
                "normal,build",
                "--prefix",
                "none",
                "--format",
                "{p}",
            ],
            cwd=root,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            check=False,
        )
        if tree.returncode != 0:
            return None
    except (OSError, json.JSONDecodeError, KeyError):
        return None

    dirs = sorted(
        {
            ws_dirs[name]
            for line in tree.stdout.splitlines()
            if line.strip() and (name := line.split()[0]) in ws_dirs
        }
    )
    if not dirs:
        return None
    return tuple(dirs), True


def _env_key_items(phone: Phone, env: Mapping[str, str]) -> list[tuple[str, str]]:
    """Only the environment variables that affect Cargo/clippy compilation for `phone.target`.
    `android_sdk.native_env` copies `os.environ`, so hashing all of `env` would include
    process-scoped variables (`IGNITE_BUILD_KEY`, `IGNITE_RESULTS`, `IGNITE_CORES`, `PWD`, `_`)
    and invalidate the Android cache between `build` and `run`."""
    suffix = phone.target.replace("-", "_")
    cargo_prefix = f"CARGO_TARGET_{suffix.upper()}_"
    names = {
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "RUSTUP_TOOLCHAIN",
        "CC",
        "CXX",
        "AR",
        "CFLAGS",
        "CXXFLAGS",
        f"CC_{suffix}",
        f"CXX_{suffix}",
        f"AR_{suffix}",
        f"CFLAGS_{suffix}",
        f"CXXFLAGS_{suffix}",
    }
    relevant: dict[str, str] = {}
    for source in (os.environ, env):
        for key, value in source.items():
            if key in names or key.startswith(cargo_prefix):
                relevant[key] = value
    return sorted(relevant.items())


def _cache_key(phone: Phone, env: Mapping[str, str]) -> str | None:
    """Digest of `KEY_PATHS` and the workspace crates compiled by `vellum_app --lib` for
    `phone.target` (the index, then working-tree changes), command flags, and target
    environment. The commit is left out, so it does not change the key.

    Returns `None` if the workspace is not a readable git checkout or Cargo cannot resolve
    the target's crate closure, which disables reuse.
    """
    root = client_paths.WORKSPACE.parent
    resolved = _target_package_dirs(root, phone.target)
    if resolved is None:
        return None
    pkg_dirs, filter_non_lib = resolved
    pathspecs = (*KEY_PATHS, *pkg_dirs)

    index_entries = _git("ls-files", "-s", "-z", "--", *pathspecs)
    status = _git(
        "status",
        "--porcelain=v1",
        "-z",
        "-uall",
        "--",
        *pathspecs,
        f":(exclude)client/{TARGET_DIR}",
    )
    if index_entries is None or status is None:
        return None

    digest = hashlib.sha256()
    digest.update(f"v{DIAGNOSTICS_VERSION}\0".encode())
    for entry in index_entries.split(b"\0"):
        if not entry:
            continue
        if filter_non_lib:
            _, sep, path_part = entry.partition(b"\t")
            if sep and _is_ignored_package_path(os.fsdecode(path_part), pkg_dirs):
                continue
        digest.update(entry + b"\0")
    digest.update(b"\0")
    digest.update(json.dumps(command(phone)).encode() + b"\0")
    digest.update(json.dumps(_env_key_items(phone, env)).encode() + b"\0")

    entries = status.split(b"\0")
    index = 0
    while index < len(entries):
        entry = entries[index]
        index += 1
        if not entry:
            continue
        xy = entry[:2]
        path_bytes = entry[3:]
        orig_bytes: bytes | None = None
        if xy[:1] in (b"R", b"C") and index < len(entries):
            orig_bytes = entries[index]
            index += 1
        rel_path = os.fsdecode(path_bytes)
        path_ignored = filter_non_lib and _is_ignored_package_path(rel_path, pkg_dirs)
        orig_ignored = orig_bytes is None or (
            filter_non_lib
            and _is_ignored_package_path(os.fsdecode(orig_bytes), pkg_dirs)
        )
        if path_ignored and orig_ignored:
            continue
        digest.update(xy + b"\0" + path_bytes + b"\0")
        if orig_bytes is not None:
            digest.update(orig_bytes + b"\0")
        if path_ignored:
            continue
        file_path = root / rel_path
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


def _load_diagnostics(phone: Phone, key: str | None) -> tuple[str, int, str] | None:
    path = diagnostics_path(phone)
    if not path.is_file() or key is None:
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
    key = _cache_key(phone, env)
    cached = _load_diagnostics(phone, key)
    if cached is not None:
        print(f"{phone.target}: inputs unchanged, reusing clippy", file=sys.stderr)
        return cached
    built = client_paths.WORKSPACE / TARGET_DIR / phone.target
    state = "warm" if built.is_dir() else "cold"
    print(f"{phone.target}: {state} clippy build", file=sys.stderr, flush=True)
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


def _select_phones(names: Sequence[str]) -> tuple[Phone, ...] | None:
    """Resolve optional target or check names to `PHONES` entries, preserving order.
    Empty `names` selects all phones. Returns `None` if any name is unknown."""
    if not names:
        return PHONES
    wanted = set(names)
    known = {phone.check for phone in PHONES} | {phone.target for phone in PHONES}
    if not wanted <= known:
        return None
    return tuple(
        phone for phone in PHONES if phone.check in wanted or phone.target in wanted
    )


def build(targets: Sequence[str] = ()) -> int:
    """Compiles each requested target (or every target when none are named) this machine can
    build, for the product that the family needs. Clippy's verdict is the check's to report,
    so a lint or a failed build is not this step's failure: the product keeps whatever units
    compiled and records each target's diagnostics so `run()` can reuse them when the inputs
    match. A machine that cannot build a target skips it, as `run` reports that as
    `cannot-run`."""
    selected = _select_phones(targets)
    if selected is None:
        print(f"unknown phone target or check: {', '.join(targets)}", file=sys.stderr)
        return 1
    for phone in selected:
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
        case [family, "build", *targets] if family == FAMILY:
            return build(targets)
        case [family, "run", *checks] if family == FAMILY:
            failed = [run(phone) for phone in PHONES if phone.check in checks]
            return int(any(failed))
        case _:
            print(
                f"usage: client_phone {FAMILY} list | {FAMILY} build [target|check]... | "
                f"{FAMILY} run <check>...",
                file=sys.stderr,
            )
            return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
