"""`vl publish canary`: proves that an install of the previous release updates to a published one
and keeps it, through the real bucket, the real updater and the release host's update code.

Two published builds were once marked bad on the owner's Mac after a clean quit during their
ten-second trial (the time after a swap in which the host watches the new version), and no step
before or after publishing performed a real update to notice it. `publish push` runs this after its
upload of the macOS platform, on the machine that published.

The canary lays out the version the channel served before the published one as a fresh install
has it after its first launch, in a temporary folder. The shipped installer is a thin
`Vellum.app` holding only the host, and that first launch downloads the channel's version into the
update folder (`vellum_update::bootstrap`). So the canary writes the thin app with the previous
version's `host-version.json`, that version's `base` files from the bucket into `update/store/`
and `update/versions/<sha>/` with its manifest, and the `update/current.json` the first launch
records. The bucket archives a manifest but not its signature, so the canary signs the previous
manifest again with the release key. The update then finds every unchanged file in the store and
fetches the library's patch, as a player's would. Its host executable is `vellum_desktop` built with `test-hooks`
from the published commit, because a release host takes no `--offscreen`, `--for` or `--data-dir`
and would open a window and use the owner's own `update/` folder. Everything else is real: the
previous release's library runs its compiled updater, which polls the public manifest on the
release host, downloads the new version, verifies it with the compiled key and asks the host to
swap on the start screen; the offscreen loop carries out the swap.

1. The full update: one run of `RUN_MS`, after which `current.json` must name the new commit
   with nothing pending and nothing bad.
2. A quit during the trial: from the same starting folder, a run that ends `QUIT_AFTER_SWAP_MS`
   after the swap (run 1's log says when the swap was requested; the run is lengthened until
   the new version has drawn before it ends), then a relaunch of `RELAUNCH_MS`. The new version
   must still be on trial when the run quits, so `current.json` must still name the previous
   version as current. The host's clean exit clears `pending` (`guard::clean_exit`), so the
   next launch starts the trial again rather than marking the version bad. After the relaunch
   the new commit must not be in `bad`, and the relaunch's log must have no "refused a
   manifest" line from the updater.

A failure is reported with `current.json` and the end of the app log. The release is already live
by then, so the canary rolls nothing back: the fix is to publish a corrected build.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from .. import paths as repo_paths, secrets, system
from ..client import swap_check, swap_run
from . import manifest, patches, release
from .manifest import FileEntry
from .store import Store

# Long enough for the updater's first poll, a download from the bucket (patches or `.zst`
# copies), the swap on the start screen and its ten-second trial.
RUN_MS: int = 90000
# How long after the swap was requested the quitting run ends: well inside the ten-second trial.
QUIT_AFTER_SWAP_MS: int = 3000
# How much longer the quitting run is made when the swap did not happen before it ended, and how
# many times it is tried.
LENGTHEN_MS: int = 5000
QUIT_ATTEMPTS: int = 3
# The relaunch only needs to start, choose a version and let the updater poll once.
RELAUNCH_MS: int = 2000
# The app log's file name, in the logs folder under the temporary home folder.
LOG_NAME: str = "vellum.jsonl"
# The message of the library's swap watch when it asks the host to swap (`SwapWatch::queue`).
SWAP_REQUESTED: str = "swap requested"
# How the updater's journal line starts when it refused a manifest (`Outcome::Refused`).
REFUSED: str = "refused a manifest"
# How many lines of the app log a failure prints.
LOG_TAIL: int = 40
APP_NAME: str = "Vellum"


class CanaryError(Exception):
    """The canary failed or could not run. The message says which and what it saw."""


# ---------------------------------------------------------------------------------------------
# What the canary concludes from `current.json` and the app log. Pure, so tests pass canned files.


def read_log(text: str) -> list[dict[str, Any]]:
    """The records of a `vellum.jsonl` journal, skipping lines that are not JSON objects (a line
    cut short by the end of the process)."""
    records = []
    for line in text.splitlines():
        try:
            record = json.loads(line)
        except ValueError:
            continue
        if isinstance(record, dict):
            records.append(record)
    return records


def swap_uptime(records: list[dict[str, Any]], sha: str) -> int | None:
    """When the first swap to `sha` was requested, in milliseconds since the process started, or
    None when the log has no such request."""
    for record in records:
        data = record.get("data")
        if (
            record.get("message") == SWAP_REQUESTED
            and isinstance(data, dict)
            and data.get("to") == sha
        ):
            uptime = record.get("uptimeMs")
            return uptime if isinstance(uptime, int) else None
    return None


def refusals(records: list[dict[str, Any]]) -> list[str]:
    """The updater's "refused a manifest" messages in the log."""
    return [
        str(r.get("message"))
        for r in records
        if r.get("source") == "update" and str(r.get("message", "")).startswith(REFUSED)
    ]


def updated_failures(current: dict[str, Any] | None, sha: str) -> list[str]:
    """Why the full update did not end with `sha` running and kept; empty when it did."""
    if current is None:
        return ["update/current.json is missing or not JSON"]
    failures = []
    if current.get("current") != sha:
        failures.append(
            f"current.json names {current.get('current')} as current, not {sha}"
        )
    if current.get("pending") is not None:
        failures.append(
            f"current.json still has {current.get('pending')} pending: the trial never ended"
        )
    if current.get("bad"):
        failures.append(f"current.json marks {current.get('bad')} bad")
    return failures


def quit_failures(current: dict[str, Any] | None, previous: str, sha: str) -> list[str]:
    """Why the quitting run did not quit while `sha` was on trial; empty when it did. `previous`
    is the version the install started with."""
    if current is None:
        return ["update/current.json is missing or not JSON after the quit"]
    if current.get("current") == sha:
        return [
            f"{sha} was already current when the run quit: its trial ended before the quit"
        ]
    if current.get("current") != previous:
        return [
            f"current.json names {current.get('current')} as current after the quit"
        ]
    return []


def kept_failures(
    current: dict[str, Any] | None, sha: str, relaunch: list[dict[str, Any]]
) -> list[str]:
    """Why a quit during the trial lost `sha`; empty when the relaunch kept it."""
    if current is None:
        return ["update/current.json is missing or not JSON after the relaunch"]
    failures = []
    if sha in (current.get("bad") or []):
        failures.append(f"the quit during the trial marked {sha} bad")
    failures.extend(f"the relaunch's updater logged: {m}" for m in refusals(relaunch))
    return failures


def fresh_current(m: manifest.Manifest, body: bytes) -> dict[str, Any]:
    """The `current.json` a fresh install's first launch writes after downloading `m`, whose
    manifest's bytes are `body` (`record_current` in `vellum_update::bootstrap`)."""
    return {
        "format": 1,
        "current": m.sha,
        "previous": None,
        "pending": None,
        "bad": [],
        "serial": m.serial,
        "channel": release.CHANNEL,
        "accepted": {
            "serial": m.serial,
            "sha": m.sha,
            "manifest": hashlib.sha256(body).hexdigest(),
        },
    }


def report(failures: list[str], current_text: str, log_text: str) -> str:
    """The failure message `publish push` and `publish canary` print."""
    tail = log_text.splitlines()[-LOG_TAIL:]
    return "\n".join(
        [
            *failures,
            "update/current.json:",
            current_text.rstrip() or "(none)",
            f"last {len(tail)} lines of {LOG_NAME}:",
            *tail,
            "The release is already live: the public channel serves it, and nothing was rolled "
            "back. Publish a corrected build to fix it.",
        ]
    )


# ---------------------------------------------------------------------------------------------
# Finding and laying out the previous release.


def archived(store: Store, platform: str) -> list[tuple[int, str]]:
    """The archived manifests of `platform` as `(serial, key)`, oldest first."""
    found = []
    for key in store.list(f"manifests/{platform}/"):
        match = patches._ARCHIVED.fullmatch(key)
        if match:
            found.append((int(match["serial"]), key))
    return sorted(found)


def releases(
    store: Store, platform: str, sha: str
) -> tuple[tuple[bytes, manifest.Manifest], tuple[bytes, manifest.Manifest]]:
    """The newest archived manifest of `sha` and the one published just before it, each as its
    bytes and parsed. Raises `CanaryError` when the archive lacks either."""
    keys = archived(store, platform)

    def load(key: str) -> tuple[bytes, manifest.Manifest]:
        found = store.get(key)
        if found is None:
            raise CanaryError(f"{key} vanished from the bucket")
        return found[0], manifest.parse(found[0])

    for index in range(len(keys) - 1, -1, -1):
        body, m = load(keys[index][1])
        if m.sha != sha:
            continue
        if index == 0:
            raise CanaryError(f"no release of {platform} was archived before {sha}")
        return (body, m), load(keys[index - 1][1])
    raise CanaryError(f"no archived manifest of {platform} names {sha}")


def fetch(store: Store, entry: FileEntry) -> bytes:
    """A file of a published version from `files/`, or its `.zst` copy, checked against its
    SHA-256."""
    found = store.get(f"files/{entry.sha256}")
    if found is not None:
        data = found[0]
    else:
        packed = store.get(f"files/{entry.sha256}.zst")
        if packed is None:
            raise CanaryError(
                f"the bucket holds neither files/{entry.sha256} nor its copy"
            )
        from compression import zstd  # pyre-ignore[21]

        data = zstd.decompress(packed[0])
    if hashlib.sha256(data).hexdigest() != entry.sha256:
        raise CanaryError(
            f"files/{entry.sha256} ({entry.path}) does not match its hash"
        )
    return data


@dataclass(frozen=True)
class Install:
    """A fresh install of the previous release in a temporary folder."""

    root: Path
    host: Path

    @property
    def app(self) -> Path:
        return self.root / f"{APP_NAME}.app"

    @property
    def executable(self) -> Path:
        return self.app / "Contents" / "MacOS" / APP_NAME

    @property
    def home(self) -> Path:
        return self.root / "home"

    @property
    def data(self) -> Path:
        return swap_run.NATIVE.data_dir_for_home(self.home)

    @property
    def update(self) -> Path:
        return self.data / "update"

    @property
    def current_file(self) -> Path:
        return self.update / "current.json"

    def current_text(self) -> str:
        try:
            return self.current_file.read_text()
        except OSError:
            return ""

    def current(self) -> dict[str, Any] | None:
        try:
            found = json.loads(self.current_text())
        except ValueError:
            return None
        return found if isinstance(found, dict) else None

    def logs(self) -> list[Path]:
        return sorted(self.home.rglob(LOG_NAME))

    def log_text(self) -> str:
        return "".join(p.read_text(errors="replace") for p in self.logs())

    def clear_logs(self) -> None:
        for p in self.logs():
            p.unlink()

    def restore_host(self) -> None:
        """Puts the `test-hooks` host back, in case the updater replaced the app's host."""
        self.executable.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(self.host, self.executable)


def lay_out(
    install: Install,
    body: bytes,
    signature: bytes,
    m: manifest.Manifest,
    files: dict[str, bytes],
) -> None:
    """Writes the thin app and the update folder a fresh install of `m` has after its first
    launch, replacing what a previous run left. `body` and `signature` are `m`'s manifest and its
    signature, and `files` its `base` files by path."""
    for folder in (install.app, install.home):
        if folder.exists():
            shutil.rmtree(folder)
    resources = install.app / "Contents" / "Resources"
    resources.mkdir(parents=True)
    (resources / "host-version.json").write_text(
        json.dumps({"commit": m.sha, "serial": m.serial}, sort_keys=True)
    )
    install.restore_host()
    store = install.update / "store"
    version = install.update / "versions" / m.sha
    store.mkdir(parents=True)
    for entry in m.files:
        if entry.path not in files:
            continue
        stored = store / entry.sha256
        stored.write_bytes(files[entry.path])
        dest = version / entry.path
        dest.parent.mkdir(parents=True, exist_ok=True)
        os.link(stored, dest)
    (version / "manifest.json").write_bytes(body)
    (version / "manifest.sig").write_bytes(signature)
    install.current_file.write_text(json.dumps(fresh_current(m, body), indent=2) + "\n")


def build_host(tree: Path, target_dir: Path) -> Path:
    """`vellum_desktop` with `test-hooks`, built from the checkout `tree` of the published commit."""
    command = swap_check.host_build_command(target_dir)
    with system.file_lock(target_dir.with_suffix(".lock")):
        built = subprocess.run(
            command, cwd=tree / "client", stdout=subprocess.PIPE, text=True, check=False
        )
    if built.returncode != 0:
        raise CanaryError("cargo could not build vellum_desktop with test-hooks")
    for line in built.stdout.splitlines():
        if not line.startswith("{"):
            continue
        message = json.loads(line)
        if (
            message.get("reason") == "compiler-artifact"
            and message.get("target", {}).get("name") == "vellum_desktop"
            and message.get("executable")
        ):
            return Path(message["executable"])
    raise CanaryError("cargo built no vellum_desktop executable")


def launch(install: Install, for_ms: int) -> tuple[int, ...]:
    """Runs the install's host offscreen for `for_ms` with the temporary home folder, and returns
    the milliseconds from each swap's request to the new version's first frame."""
    try:
        return swap_run.run_host(
            install.executable,
            install.home,
            ["--data-dir", str(install.data), "--offscreen", "--for", str(for_ms)],
            timeout_s=for_ms // 1000 + swap_run.PROCESS_TIMEOUT_S,
            label="canary",
        ).swap_mss
    except swap_run.SwapCheckError as e:
        raise CanaryError(str(e)) from None


# ---------------------------------------------------------------------------------------------
# The two runs.

# Runs the install for a number of milliseconds and returns, for each swap the run made, the
# milliseconds from the request to the new version's first frame.
Launch = Callable[[Install, int], tuple[int, ...]]


@dataclass
class Canary:
    install: Install
    body: bytes
    signature: bytes
    previous: manifest.Manifest
    files: dict[str, bytes]
    sha: str
    launch: Launch = launch
    out: Callable[[str], None] = print
    lines: list[str] = field(default_factory=list)

    def step(self, line: str) -> None:
        self.lines.append(line)
        self.out(line)

    def reset(self) -> None:
        lay_out(self.install, self.body, self.signature, self.previous, self.files)

    def fail(self, failures: list[str]) -> CanaryError:
        return CanaryError(
            report(failures, self.install.current_text(), self.install.log_text())
        )

    def full_update(self) -> int:
        """Run 1. Returns when the swap was requested, in milliseconds after the start."""
        self.reset()
        self.launch(self.install, RUN_MS)
        records = read_log(self.install.log_text())
        failures = updated_failures(self.install.current(), self.sha)
        swapped = swap_uptime(records, self.sha)
        if swapped is None:
            failures.insert(0, f"no swap to {self.sha} was requested in {RUN_MS} ms")
        if failures:
            raise self.fail(failures)
        assert swapped is not None
        self.step(
            f"run 1, the full update: swap requested {swapped} ms after the start; "
            f"current.json names {self.sha[:12]}, nothing pending, nothing bad"
        )
        return swapped

    def quit_in_trial(self, swapped: int) -> None:
        """Run 2: a quit `QUIT_AFTER_SWAP_MS` after the swap, then a relaunch."""
        for_ms = swapped + QUIT_AFTER_SWAP_MS
        at: int | None = None
        drew: tuple[int, ...] = ()
        for _ in range(QUIT_ATTEMPTS):
            self.reset()
            drew = self.launch(self.install, for_ms)
            at = swap_uptime(read_log(self.install.log_text()), self.sha)
            if at is not None and at < for_ms and drew:
                break
            for_ms += LENGTHEN_MS
        else:
            raise self.fail(
                [
                    f"{self.sha} did not draw before the run ended, {QUIT_ATTEMPTS} times, "
                    f"the last at {for_ms - LENGTHEN_MS} ms"
                ]
            )
        assert at is not None
        failures = quit_failures(self.install.current(), self.previous.sha, self.sha)
        if failures:
            raise self.fail(failures)
        self.install.clear_logs()
        self.install.restore_host()
        self.launch(self.install, RELAUNCH_MS)
        failures = kept_failures(
            self.install.current(), self.sha, read_log(self.install.log_text())
        )
        if failures:
            raise self.fail(failures)
        self.step(
            f"run 2, a quit during the trial: {self.sha[:12]} drew {drew[0]} ms after the swap "
            f"was requested, and the run quit {for_ms - at} ms after the request, inside its "
            f"trial; the relaunch kept {self.sha[:12]} and refused no manifest"
        )

    def run(self) -> None:
        self.quit_in_trial(self.full_update())


def check(
    store: Store,
    platform: str,
    sha: str,
    tree: Path,
    target_dir: Path,
    signer: release.Signer,
    out: Callable[[str], None] = print,
) -> list[str]:
    """Runs the canary of the published `sha` in a temporary folder, with the host built from
    `tree` and the previous manifest signed again by `signer`. Returns its summary lines; raises
    `CanaryError`."""
    (_, new), (body, previous) = releases(store, platform, sha)
    if previous.interface[0] != new.interface[0]:
        line = (
            f"canary skipped: the previous release {previous.sha[:12]} has interface major "
            f"{previous.interface[0]} and {sha[:12]} has {new.interface[0]}, so no install "
            f"updates from one to the other"
        )
        out(line)
        return [line]
    out(
        f"canary: serial {previous.serial} ({previous.sha[:12]}) to serial {new.serial} "
        f"({sha[:12]}) on {platform}"
    )
    signature = signer.sign(body, f"{platform}.json", release.system_clock())
    wanted = [f for f in previous.files if f.group == manifest.BASE_GROUP]
    with ThreadPoolExecutor(max_workers=min(8, os.cpu_count() or 1)) as pool:
        files = dict(
            zip((f.path for f in wanted), pool.map(lambda f: fetch(store, f), wanted))
        )
    out(f"downloaded {len(files)} files of {previous.sha[:12]}")
    host = build_host(tree, target_dir)
    out(f"built the test-hooks host from {sha[:12]}")
    with tempfile.TemporaryDirectory(prefix="vellum-canary-") as tmp:
        canary = Canary(
            Install(Path(tmp), host), body, signature, previous, files, sha, out=out
        )
        canary.run()
        return canary.lines


def run_for(r: release.Release, store: Store, sha: str, signer: release.Signer) -> int:
    """Runs the canary for a publish of `sha` whose tree is checked out, printing the outcome.
    Returns the exit status."""
    try:
        check(
            store,
            r.platform,
            sha,
            r.root / "tree",
            r.root / "canary-host",
            signer,
            r.step,
        )
    except (CanaryError, manifest.ManifestError) as e:
        print(f"publish canary: failed: {e}", file=sys.stderr)
        return 1
    return 0


def command(args: argparse.Namespace) -> int:
    """`vl publish canary [--commit <sha>]`: the canary of the commit the public channel serves,
    or of `--commit`, which must have been published."""
    if sys.platform != "darwin":
        print("publish canary: only macOS is published for now", file=sys.stderr)
        return 1
    from .cli import _with_store

    def run(have: secrets.Secrets, store: Store) -> int:
        try:
            have.require("manifest_key_path")
            signer = release.Signer(
                release.secret_key(Path(have.get("manifest_key_path")))
            )
        except (secrets.NotConfigured, secrets.SecretsError) as e:
            print(f"publish canary: {e}", file=sys.stderr)
            return 1
        r = release.Release(args.platform, repo_paths.cache_root())
        if args.commit is None:
            served = manifest.served(store, release.CHANNEL, args.platform)
            if not served:
                print(f"publish canary: {args.platform} has nothing published")
                return 1
            sha = served[max(served)].sha
        else:
            try:
                sha = r.git("rev-parse", "--verify", f"{args.commit}^{{commit}}")
            except release.Stop as e:
                print(f"publish canary: {e}", file=sys.stderr)
                return 1
        r.root.mkdir(parents=True, exist_ok=True)
        with system.file_lock(r.root / "publish.lock"):
            try:
                release.prepare_tree(r, sha)
            except release.Stop as e:
                print(f"publish canary: {e}", file=sys.stderr)
                return 1
            return run_for(r, store, sha, signer)

    return _with_store(run)


def register(verbs: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    v = verbs.add_parser(
        "canary", help="update an install of the previous release to a published one"
    )
    v.add_argument(
        "--commit", metavar="SHA", help="a published commit other than the public one"
    )
    v.add_argument("--platform", choices=(release.MACOS,), default=release.MACOS)
    v.set_defaults(func=command)
