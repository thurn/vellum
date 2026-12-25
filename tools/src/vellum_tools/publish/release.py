"""`vl publish push` and `vl publish installer`: build a commit of `staging` and send it to the
installed copies of the app.

`push` checks the commit out in a reused tree under `$VELLUM_CACHE/publish/<platform>/tree`, runs
the release build there, signs the game library on macOS and Windows, and writes a
manifest one serial above the one the public channel serves, signed with the manifest key. It
uploads each listed file the bucket does not hold yet to `files/<sha256>`, with a zstd-compressed
copy at `files/<sha256>.zst` when that is smaller (`put_file`) and patches from the files of the
last few versions it published (`patches`), uploads the debug files
to Sentry when Sentry is configured, and then replaces the public channel's manifest. Each install
follows the public channel unless it was started with `--channel canary`, and downloads the new
version at its next poll. Nothing is tested before the upload: the host's launch guard returns an
install to its previous version when a new one crashes at launch, and pushing an older commit
again (with `--commit`) undoes a bad push. After a macOS push, `canary` updates a temporary
install of the previous release to the new one through the bucket and fails the push, without
rolling it back, when the install does not keep the new version.

On Linux, every release offers the host from the same build as the library. The Debian package
contains only the launcher and its desktop files. It gets the host from the signed manifest.

On macOS, `installer` also packs, signs and notarizes the disk image. It packs
a signed seed manifest for the initial launch, then uploads the host's files to `files/<sha256>`
and offers them in the public manifest of the same release. It saves the offer in
`installers/<platform>/host.json` for later pushes. A `push` whose library has a newer C
interface than that recorded host packs the installer too, because an installed host is replaced
only by the host a manifest offers, and a library uses the features of a newer minor only in a
host that has them. Windows does the same with the signed `Vellum.exe`.

The public Windows and Linux installers (`manifest.SETUP_PLATFORMS`) stay as they are unless the
command was `installer --replace-public-installer`, which needs the owner's yes: download checks
treat a rebuilt file as a new one. Neither carries any of the app. They read a manifest of their own
(`manifest.setup_key`), which names the newest host and game of any interface major. Each platform uploads its
installer to `installers/<platform>/<sha12>/<serial>/` and points
`installers/<platform>/latest.json`, which the download page reads, at it. A copy goes to an
address that never changes, which that page links to (`installers.DOWNLOADS`). Both add the
version to `releases.json`, which the releases page lists (`history`), and then upload the site
under `data/site/` of the checkout running the tools (`page`), so the pages never fall behind
the `releases.json` format these tools write. A host refuses a library
built for another C interface major version, so each major has its own channel file
(`manifest.channel_key`). The first build of a new major needs the `installer` command, and the hosts
installed before it keep polling their own major's file, which a later push of that major can
still update.

One person publishes, by hand, so nothing guards against two publishers at once beyond a lock on
this machine's tree, and nothing deletes old files from the bucket.
"""

from __future__ import annotations

import argparse
import hashlib
import http.client
import os
import shutil
import subprocess
import sys
from collections.abc import Callable
from dataclasses import dataclass, field, replace
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

from .. import cache_prune, fonts, paths, secrets, system
from ..client import release_build
from . import (
    history,
    installers,
    manifest,
    minisign,
    page,
    pack_ios,
    pack_linux,
    pack_macos,
    pack_windows,
    patches,
    symbols as symbols_module,
)
from .installers import IMMUTABLE, host_key, latest_key, write_host
from .manifest import FileEntry
from .store import MemoryStore, Store

MACOS: str = "macos-arm64"
ALL_PLATFORMS: str = "all"
# A recent macOS publish left 1.9 GB of newly modified target files and 0.51 GB of output.
# Allow for rebuilding the full 8.1 GB target as well as linking and packaging overhead.
PUBLISH_MIN_FREE_GB = 12.0
CHANNEL: str = "public"
# How `put_file` compresses: zstd level 19 with an 8 MiB window (`window_log` 23), the window
# that level already uses for large inputs. A 128 MiB window made the game library only 2.5%
# smaller, and every client's decoder would have had to hold a window that size.
ZSTD_LEVEL: int = 19
ZSTD_WINDOW_LOG: int = 23
# The compressed copy is uploaded only when it is at least this fraction smaller than the file.
# Audio and images barely compress, and the client downloads the file itself when no copy exists.
ZSTD_MIN_SAVING: float = 0.05

# Runs a command in a folder and returns its result, never raising for a non-zero exit.
Runner = Callable[[list[str], Path], "subprocess.CompletedProcess[str]"]
# Runs the release build of a commit from a checkout into a folder and returns the size report.
Builder = Callable[[str, Path, Path], dict[str, dict[str, Any]]]
# `(interface, save_format)` of the library at a path.
Facts = Callable[[str], tuple[tuple[int, int], int]]
# Signs the game library in the release build's folder in place: `sign(built, identity)`.
LibrarySigner = Callable[[Path, str], None]
# Packs the installer from the release build's folder with the signed manifest as its seed:
# `pack(commit, built, manifest_bytes, signature, identity, notary_profile)`.
Packer = Callable[[str, Path, bytes, bytes, str, str | None], Path]
# The installed host's files as `(path under host/, file on disk)`, given the packed installer.
HostFiles = Callable[[Path], list[tuple[str, Path]]]
# Uploads a commit's debug files.
SymbolsUpload = Callable[[str, list[Path], secrets.Secrets], bool]


class Stop(Exception):
    """The publish cannot finish. The message says why."""


def secret_key(path: Path) -> minisign.SecretKey:
    """The manifest signing key in the file at `path`. Raises `secrets.SecretsError` when group
    or others can read the file: the key is stored unencrypted, so its mode is all that keeps it
    private."""
    return minisign.parse_secret_key(secrets.read_private(path))


@dataclass(frozen=True)
class Signer:
    """Signs manifests with the key at the secrets file's `manifest_key_path`."""

    secret: minisign.SecretKey

    def sign(self, data: bytes, name: str, now: datetime) -> bytes:
        comment = f"timestamp:{int(now.timestamp())}\tfile:{name}"
        return minisign.sign(self.secret, data, comment)


def system_clock() -> datetime:
    return datetime.now(timezone.utc)


def format_time(when: datetime) -> str:
    return when.astimezone(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def run_command(command: list[str], cwd: Path) -> subprocess.CompletedProcess[str]:
    try:
        return subprocess.run(
            command, cwd=cwd, check=False, capture_output=True, text=True
        )
    except FileNotFoundError:
        return subprocess.CompletedProcess(command, 127, "", f"{command[0]}: not found")


def default_build(
    commit: str, tree: Path, out_dir: Path, platform: str
) -> dict[str, dict[str, Any]]:
    """The release build of the checkout `tree`, with its target folder beside the tree so that
    cleaning the tree keeps the build warm."""
    return release_build.build_release_artifacts(
        commit,
        out_dir,
        root=tree,
        cross_linux=platform == pack_linux.PLATFORM,
        cross_windows=platform == pack_windows.PLATFORM,
        workspace=tree / "client",
        target_dir=tree.parent / "target",
    )


def default_sign_library(built: Path, identity: str) -> None:
    pack_macos.prepare_library(built, identity=identity)


def default_pack(
    commit: str,
    built: Path,
    body: bytes,
    signature: bytes,
    identity: str,
    notary_profile: str | None,
) -> Path:
    return pack_macos.pack(
        commit,
        built,
        body,
        signature,
        library_signed=True,
        identity=identity,
        notary_profile=notary_profile,
    ).installer


def default_host_files(packed: Path) -> list[tuple[str, Path]]:
    """Every file of the signed, notarized and stapled `Vellum.app` that `pack_macos.pack` left
    beside the disk image, as `host/Vellum.app/...`."""
    app = packed.parent / f"{pack_macos.APP_NAME}.app"
    return [
        (f"host/{app.name}/{p.relative_to(app).as_posix()}", p)
        for p in sorted(app.rglob("*"))
        if p.is_file()
    ]


def default_symbols(commit: str, found: list[Path], have: secrets.Secrets) -> bool:
    return symbols_module.upload_symbols(commit, found, have)


@dataclass
class Release:
    """Everything a publish reaches outside itself, so that a test can replace each part."""

    platform: str
    cache: Path
    runner: Runner = run_command
    build: Builder | None = None
    facts: Facts | None = None
    sign_library: LibrarySigner = default_sign_library
    # Opens the Authenticode signer of a `windows-x64` publish, or None in a dry run.
    windows_signing: Callable[[], pack_windows.Signing | None] = pack_windows.Signing
    pack: Packer = default_pack
    host_files: HostFiles = default_host_files
    build_ios: Callable[[str, int, Path, Path, Path], pack_ios.Package] | None = (
        pack_ios.build if sys.platform == "darwin" else None
    )
    upload_symbols: SymbolsUpload = default_symbols
    clock: Callable[[], datetime] = system_clock
    repo: Path = paths.REPO
    out: Callable[[str], None] = print
    lines: list[str] = field(default_factory=list)

    @property
    def root(self) -> Path:
        return self.cache / "publish" / self.platform

    def step(self, line: str) -> None:
        self.lines.append(line)
        self.out(line)

    def git(self, *args: str, cwd: Path | None = None) -> str:
        result = self.runner(["git", *args], cwd or self.repo)
        if result.returncode != 0:
            raise Stop(f"git {' '.join(args)} failed: {result.stderr.strip()}")
        return result.stdout.strip()


def resolve_commit(r: Release, commit: str | None) -> str:
    """The full hash of `commit`, or of the remote's newest `staging` after fetching it."""
    if commit is None:
        r.git("fetch", "origin", "staging")
        commit = "origin/staging"
    return r.git("rev-parse", "--verify", f"{commit}^{{commit}}")


def prepare_tree(r: Release, sha: str) -> Path:
    """A clean detached checkout of `sha` at the platform's reused tree."""
    tree = r.root / "tree"
    if (tree / ".git").exists():
        r.git("checkout", "--detach", "--force", sha, cwd=tree)
        r.git("clean", "-ffdx", cwd=tree)
    else:
        if tree.exists():
            shutil.rmtree(tree)
        tree.parent.mkdir(parents=True, exist_ok=True)
        r.git("worktree", "prune")
        r.git("worktree", "add", "--detach", str(tree), sha)
    return tree


def prepare_fonts(r: Release, tree: Path) -> None:
    """Stages the pinned Japanese font group into `tree` after cleaning it, before the build."""
    manifest_path = tree / "data" / "fonts.json"
    if not manifest_path.is_file():
        return
    target_root = tree / "data" / "fonts"
    try:
        installed = fonts.install_group(
            "ja",
            manifest_path=manifest_path,
            target_root=target_root,
            cache_root=r.cache / "fonts",
        )
    except (KeyError, ValueError, OSError, http.client.HTTPException) as error:
        shutil.rmtree(target_root / "ja", ignore_errors=True)
        r.step(f"optional group font-ja left out: {error}")
        return
    r.step(f"staged optional group font-ja ({len(installed)} files)")


def _debug(path: Path, built: Path) -> bool:
    parts = path.relative_to(built).parts
    return path.suffix == ".pdb" or any(p.endswith(".dSYM") for p in parts)


def version_files(built: Path) -> list[Path]:
    """Exclude debug files, the size report, the separately updated host, the Windows installer, and
    the Linux launcher with its license notices."""
    hosts = {release_build.host_name(platform) for platform in ("linux", "win32")}
    hosts |= {pack_linux.LAUNCHER_NAME, release_build.LINUX_COPYRIGHT}
    hosts.add(release_build.SETUP_BUILD.output("win32"))
    return sorted(
        p
        for p in built.rglob("*")
        if p.is_file()
        and not _debug(p, built)
        and p.relative_to(built).as_posix() not in hosts
        and p.name != release_build.SIZE_REPORT
    )


def debug_paths(built: Path) -> list[Path]:
    """The `.dSYM` folders and `.pdb` files of the release build, outermost only."""
    found = sorted(p for p in built.rglob("*") if p.name.endswith((".dSYM", ".pdb")))
    return [p for p in found if not any(q != p and q in p.parents for q in found)]


def entries(built: Path, files: list[Path]) -> list[FileEntry]:
    out = []
    for path in files:
        rel = path.relative_to(built).as_posix()
        data = path.read_bytes()
        out.append(
            FileEntry(
                rel,
                hashlib.sha256(data).hexdigest(),
                len(data),
                group=release_build.file_group(rel),
            )
        )
    return out


def put_absent(store: Store, key: str, data: bytes) -> bool:
    """Uploads `data` to a content-addressed key unless it is there. True when uploaded."""
    if store.exists(key):
        return False
    store.put(key, data, "application/octet-stream", IMMUTABLE)
    return True


def compress(data: bytes) -> bytes | None:
    """`data` as one zstd frame that records its size, or None when that saves less than
    `ZSTD_MIN_SAVING`. The updater decodes it (`compressed` in `vellum_update`) and checks the
    result's size and SHA-256 against the manifest."""
    # The standard library has zstd from Python 3.14, the least version `requires-python` allows,
    # and Pyre's stubs predate the module.
    from compression import zstd  # pyre-ignore[21]

    option = zstd.CompressionParameter
    packed = zstd.compress(
        data,
        options={
            option.compression_level: ZSTD_LEVEL,
            option.window_log: ZSTD_WINDOW_LOG,
            option.nb_workers: os.cpu_count() or 1,
        },
    )
    return packed if len(packed) <= len(data) * (1 - ZSTD_MIN_SAVING) else None


@dataclass(frozen=True)
class Prepared:
    """What `put_file` will do for one file, decided before the manifest is built so that its
    entry can say whether the `.zst` copy exists. `present` is true when the bucket already holds
    the file, `packed` is the compressed copy to upload with a new file, and `zst` says whether
    `files/<sha256>.zst` exists once `put_file` has run."""

    present: bool
    packed: bytes | None
    zst: bool


def prepare_file(store: Store, sha256: str, data: bytes) -> Prepared:
    """Checks whether the bucket holds `files/<sha256>` and, for a new file, compresses it. A file
    the bucket already holds keeps the copy it has, or its lack of one."""
    if store.exists(f"files/{sha256}"):
        return Prepared(True, None, store.exists(f"files/{sha256}.zst"))
    packed = compress(data)
    return Prepared(False, packed, packed is not None)


def put_file(
    store: Store, sha256: str, data: bytes, prepared: Prepared | None = None
) -> bool:
    """Uploads `data` to `files/<sha256>` unless it is there, and then also its compressed copy to
    `files/<sha256>.zst` when `compress` makes one. True when the file was uploaded. A file the
    bucket already holds is left as it is, so a file that does not compress is compressed once,
    not at every push. `prepared` is `prepare_file`'s answer, when the caller already has it.
    """
    if prepared is None:
        prepared = prepare_file(store, sha256, data)
    if prepared.present or not put_absent(store, f"files/{sha256}", data):
        return False
    if prepared.packed is not None:
        store.put(f"files/{sha256}.zst", prepared.packed, "application/zstd", IMMUTABLE)
    return True


def read_host(
    store: Store, platform: str
) -> tuple[manifest.HostRelease, list[FileEntry]] | None:
    try:
        return installers.read_host(store, platform)
    except ValueError as e:
        raise Stop(str(e)) from None


def upload_host_files(store: Store, files: list[tuple[str, Path]]) -> list[FileEntry]:
    """Uploads the host's files and returns their manifest entries."""
    listed = []
    for rel, path in files:
        data = path.read_bytes()
        sha256 = hashlib.sha256(data).hexdigest()
        prepared = prepare_file(store, sha256, data)
        put_file(store, sha256, data, prepared)
        listed.append(
            FileEntry(rel, sha256, len(data), manifest.HOST_GROUP, prepared.zst)
        )
    return listed


def publish(
    r: Release,
    store: Store,
    signer: Signer,
    have: secrets.Secrets,
    *,
    commit: str | None,
    installer: bool,
    identity: str,
    notary_profile: str | None,
    new_host: bool = False,
) -> manifest.Manifest:
    """Builds `commit` (or `origin/staging`) and makes the public channel serve it, packing and
    uploading the installer first when `installer` is set. `new_host` offers this build's host, which
    a new interface major needs, but leaves the public installer as it is. The command holds
    `publish.lock` on `r.root` while it runs this and the canary. Raises `Stop`."""
    try:
        cache_prune.require_free_space(
            r.cache,
            minimum_gb=PUBLISH_MIN_FREE_GB,
            protected=(r.root / "target",),
            locked_publish=r.root,
        )
    except SystemExit as error:
        raise Stop(str(error)) from None
    platform = r.platform
    sha = resolve_commit(r, commit)
    r.step(f"{platform}: commit {sha}")
    tree = prepare_tree(r, sha)
    prepare_fonts(r, tree)
    built = r.root / "out" / sha[:12]
    if built.exists():
        shutil.rmtree(built)
    linux = platform == pack_linux.PLATFORM
    asked_for_installer = installer
    # Linux offers the host of every release, so it packs only an installer it will upload.
    installer = installer or (new_host and not linux)
    report = (
        r.build(sha, tree, built)
        if r.build
        else default_build(sha, tree, built, platform)
    )
    r.step(f"built {len(report)} files into {built}")
    library = built / manifest.LIBRARY_NAMES[platform]
    if not library.exists():
        raise Stop(f"the release build has no {library.name}")
    # A Mac cannot load an ELF or PE library. The linked image carries the same facts.
    facts = r.facts or (
        manifest.read_library_facts
        if platform == MACOS
        else manifest.read_embedded_library_facts
    )
    interface, save_format = facts(str(library))
    library_debug = None
    offered = None
    if linux:
        host = built / release_build.host_name("linux")
        if not host.is_file():
            raise Stop(f"the release build has no {host.name}")
        pack_linux.check_glibc("host executable", host.read_bytes())
        pack_linux.check_glibc("game library", library.read_bytes())
        offered = [(f"host/{host.name}", host)]
    else:
        # Check debug files before uploading anything on platforms that split them out.
        try:
            library_debug = symbols_module.library_debug_file(built, library.name)
        except symbols_module.SymbolsError as e:
            raise Stop(str(e)) from None
    windows = platform == pack_windows.PLATFORM
    signing = r.windows_signing() if windows else None
    try:
        if signing is not None:
            # Smart App Control can block an unsigned DLL, so the DLL is signed (and `sign`
            # verifies it) before its hash goes in the manifest.
            signing.prepare_library(built)
        elif platform == MACOS:
            r.sign_library(built, identity)
    except pack_windows.PackError as e:
        raise Stop(f"signing the library failed: {e}") from None
    files = version_files(built)
    by_path = {f.relative_to(built).as_posix(): f for f in files}
    # Each entry says whether its `.zst` copy exists, so the updater asks only for those that do.
    # That is decided now, before the seed manifest is built, and uploaded below.
    unmarked = entries(built, files)
    prepared = {
        e.sha256: prepare_file(store, e.sha256, by_path[e.path].read_bytes())
        for e in unmarked
    }
    listed = [replace(e, zst=prepared[e.sha256].zst) for e in unmarked]
    recorded = None if linux else read_host(store, platform)
    if not installer and recorded and tuple(recorded[0].interface) < tuple(interface):
        # The library relies on its host for each request kind and call of a newer minor (a swap
        # in the middle of a game needs the resume check of interface 2.13, for example). An
        # installed host is replaced only by the host a manifest offers, so a push that offered
        # the older recorded host would leave every install without those features for good.
        adhoc = platform != MACOS or identity == pack_macos.ADHOC_IDENTITY
        if notary_profile is None and not adhoc:
            raise Stop(
                f"{platform}: the offered host is interface {recorded[0].interface}, this build "
                f"is {interface}, and packing its host needs apple_notary_profile"
            )
        r.step(
            f"the offered host is interface {recorded[0].interface} and this build is "
            f"{interface}: packing the installer to offer its host"
        )
        installer = True
    served = manifest.served(store, CHANNEL, platform)
    major = max(interface[0], manifest.UNSUFFIXED_MAJOR)
    new_installer = asked_for_installer if windows else installer
    if served and major not in served and not (new_installer or new_host):
        raise Stop(
            f"{platform}: nothing serves interface major {interface[0]} yet, and no installed "
            f"host can load it; run `publish installer --platform {platform}` for the first build "
            f"of a new major"
        )
    serial = history.next_serial(store, CHANNEL, platform, sha, served)
    ios = None
    if platform == MACOS and r.build_ios is not None:
        ios = r.build_ios(sha, serial, tree, built / "ios", r.root / "target")
    now = r.clock()
    built_at = format_time(now)
    host_release, host_entries = recorded if recorded and not installer else (None, [])
    m = manifest.build(
        serial=serial,
        sha=sha,
        built_at=built_at,
        platform=platform,
        interface=interface,
        save_format=save_format,
        files=listed + host_entries,
        bad=[],
        host=host_release,
    )
    packed = None
    if installer and linux:
        packed = pack_linux.pack_deb(sha, built, manifest.to_bytes(m)).installer
    elif installer:
        # The seed goes inside the host bundle, so the bundle's hashes depend on it.
        seed = manifest.to_bytes(m)
        seed_signature = signer.sign(seed, f"{platform}.json", now)
        if windows:
            packed, offered = pack_windows.pack_release(
                sha, built, seed, signing, out_dir=built / "package"
            )
        else:
            packed = r.pack(sha, built, seed, seed_signature, identity, notary_profile)
            offered = r.host_files(packed)
    if signing is not None:
        # Check the bytes that are about to be uploaded, not only those that were signed.
        try:
            signing.verify(library)
        except pack_windows.PackError as e:
            raise Stop(f"the library is not signed: {e}") from None
    distinct = {e.sha256: e for e in listed}.values()
    uploaded = sum(
        put_file(store, e.sha256, by_path[e.path].read_bytes(), prepared[e.sha256])
        for e in distinct
    )
    r.step(f"uploaded {uploaded} of {len(listed)} files (the bucket held the rest)")
    bases = patches.recent(store, platform, served.values())
    made = patches.put_patches(
        store,
        patches.wanted(listed, bases),
        lambda e: by_path[e.path].read_bytes(),
        r.root / "bases",
        r.step,
    )
    r.step(f"uploaded {made} patches from serials {[b.serial for b in bases]}")
    if offered is not None:
        host_release = manifest.HostRelease(serial, sha, interface)
        host_files = upload_host_files(store, offered)
        m = manifest.build(
            serial=serial,
            sha=sha,
            built_at=built_at,
            platform=platform,
            interface=interface,
            save_format=save_format,
            files=listed + host_files,
            bad=[],
            host=host_release,
        )
        write_host(store, platform, host_release, host_files)
        r.step(f"host recorded: {len(host_files)} files, serial {serial}")
    body = manifest.to_bytes(m)
    signature = signer.sign(body, f"{platform}.json", now)
    r.step(f"manifest signed: {len(m.files)} files, serial {serial}")
    if library_debug is None:
        r.step("symbols not uploaded: the Linux build has no separate debug files")
    elif have.missing(symbols_module.KEYS):
        r.step("symbols not uploaded: Sentry is not configured")
    else:
        found = debug_paths(built)
        if library_debug not in found:
            raise Stop(f"{library_debug.name} is not among the debug files to upload")
        r.upload_symbols(sha, found, have)
        r.step("symbols uploaded")
    # `bases` is newest first, so its first manifest is the version published just before.
    download = history.download_size(store, m, bases[0] if bases else None)
    entry = history.from_manifest(m, download)
    public_host = pack_ios.PUBLIC_HOST
    if have.has("public_host"):
        public_host = str(have.get("public_host"))
    if packed is not None and not new_installer:
        r.step(
            f"the public {packed.name} is unchanged; only its host is offered (see "
            f"client/crates/vellum_setup/AGENTS.md)"
        )
    elif packed is not None:
        image = packed.read_bytes()
        key = installers.upload(store, platform, sha, serial, packed.name, image)
        entry = history.from_manifest(m, download, key, len(image))
        r.step(f"installer at https://{public_host}/{key}")
    try:
        manifest.write_channel(store, CHANNEL, platform, body, signature)
    except manifest.Refused as e:
        raise Stop(str(e)) from None
    r.step(f"published {sha[:12]} to {CHANNEL} on {platform} as serial {serial}")
    patches.archive(store, m, body)
    # The channel already serves the version, so a history that cannot be written is reported
    # and left for `publish history --rebuild`, not treated as a failed publish.
    try:
        if ios is None:
            history.record(store, entry)
        else:
            pack_ios.publish(store, ios, entry, public_host)
        r.step(f"recorded serial {serial} in {history.KEY}")
    except history.HistoryError as e:
        if ios is not None:
            raise Stop(
                f"macOS was published, but iOS release metadata failed: {e}"
            ) from None
        r.step(f"{history.KEY} not updated: {e}")
    page.publish_with_release(store, r.repo, r.step)
    return m


def target_platforms(requested: str, host: str | None = None) -> tuple[str, ...]:
    """Platforms to publish for `--platform <requested>` on `host` (`sys.platform` by default).
    Raises `Stop` when `host` cannot publish the requested platform(s)."""
    os_name = sys.platform if host is None else host
    by_host = {"darwin": manifest.PLATFORMS, "linux": (pack_linux.PLATFORM,)}
    supported = by_host.get(os_name, ())
    if requested == ALL_PLATFORMS:
        if not supported:
            raise Stop(f"cannot publish from {os_name}")
        return supported
    if requested not in supported:
        raise Stop(f"cannot publish {requested} from {os_name}")
    return (requested,)


def _open_publish_context(
    args: argparse.Namespace,
    targets: tuple[str, ...],
    installer: bool,
    name: str,
) -> tuple[Store, Signer, secrets.Secrets, str, str | None] | None:
    """Loads secrets, store, signer and Apple credentials once for all target platforms."""
    if args.dry_run:
        return (
            MemoryStore(),
            Signer(minisign.generate()),
            secrets.fake({}),
            pack_macos.ADHOC_IDENTITY,
            None,
        )
    from .cli import open_store

    identity, profile = pack_macos.ADHOC_IDENTITY, None
    try:
        have = secrets.load()
        have.require("manifest_key_path")
        if MACOS in targets:
            have.require("apple_identity")
            if installer:
                have.require("apple_notary_profile")
        if pack_windows.PLATFORM in targets:
            # Azure sign-ins expire. Find that out now, before any platform is published.
            pack_windows.check_ready(have)
        store = open_store(have)
        if store is None:
            return None
        signer = Signer(secret_key(Path(have.get("manifest_key_path"))))
        if MACOS in targets:
            identity = str(have.get("apple_identity"))
            # A push that changes the interface may need to pack an installer too.
            if have.has("apple_notary_profile"):
                profile = str(have.get("apple_notary_profile"))
            if identity == pack_macos.ADHOC_IDENTITY:
                # The hardened host refuses a library without its Team ID.
                print(
                    f"{name}: apple_identity is ad hoc ('-'); use --dry-run",
                    file=sys.stderr,
                )
                return None
    except (secrets.NotConfigured, secrets.SecretsError, pack_windows.PackError) as e:
        print(f"{name}: {e}", file=sys.stderr)
        return None
    return store, signer, have, identity, profile


def command(args: argparse.Namespace, r: Release | None = None) -> int:
    """`vl publish push` and `vl publish installer`. Exits 1 when a secret is missing or the
    publish stopped."""
    installer = args.verb == "installer"
    name = f"publish {args.verb}"
    if args.replace_public_installer and args.platform not in manifest.SETUP_PLATFORMS:
        print(
            f"{name}: --replace-public-installer needs --platform windows-x64 or linux-x64",
            file=sys.stderr,
        )
        return 1
    if r is not None:
        releases = [r]
        targets = (r.platform,)
    else:
        try:
            targets = target_platforms(args.platform)
        except Stop as e:
            print(f"{name}: {e}", file=sys.stderr)
            return 1
        releases = [Release(platform, paths.cache_root()) for platform in targets]
    ctx = _open_publish_context(args, targets, installer, name)
    if ctx is None:
        return 1
    store, signer, have, identity, profile = ctx
    resolved_sha: str | None = args.commit
    for target in releases:
        if args.dry_run:
            target.windows_signing = lambda: None
        target.root.mkdir(parents=True, exist_ok=True)
        try:
            with system.file_lock(target.root / "publish.lock"):
                published = publish(
                    target,
                    store,
                    signer,
                    have,
                    commit=resolved_sha,
                    installer=installer
                    and (
                        target.platform not in manifest.SETUP_PLATFORMS
                        or args.replace_public_installer
                    ),
                    new_host=installer,
                    identity=identity,
                    notary_profile=profile,
                )
                resolved_sha = published.sha
                # Only macOS has a host the canary can run, and a dry run serves no install.
                if not args.dry_run and target.platform == MACOS:
                    from . import canary

                    if canary.run_for(target, store, published.sha, signer) != 0:
                        print(f"{name}: the canary failed", file=sys.stderr)
                        return 1
        except (
            Stop,
            release_build.Refused,
            manifest.ManifestError,
            pack_ios.PackError,
            pack_linux.PackError,
            pack_macos.PackError,
            pack_windows.PackError,
            symbols_module.SymbolsError,
        ) as e:
            print(f"{name}: stopped: {e}", file=sys.stderr)
            return 1
    if args.dry_run:
        releases[-1].step(
            "dry run: the uploads above went to a bucket in memory; nothing left this machine"
        )
    return 0


def register(verbs: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    for verb, help_text in (
        ("push", "build staging and send it to every installed copy"),
        (
            "installer",
            "push, offer this build's host, and upload a new macOS disk image. Windows and "
            "Linux keep their public installers",
        ),
    ):
        v = verbs.add_parser(verb, help=help_text)
        v.add_argument(
            "--commit", metavar="SHA", help="a commit other than origin/staging"
        )
        v.add_argument(
            "--platform",
            choices=(*manifest.PLATFORMS, ALL_PLATFORMS),
            default=ALL_PLATFORMS,
        )
        v.add_argument(
            "--dry-run",
            action="store_true",
            help="build and sign ad hoc into memory; upload nothing",
        )
        v.set_defaults(func=command, replace_public_installer=False)
        if verb == "installer":
            v.add_argument(
                "--replace-public-installer",
                action="store_true",
                help="replace the public Windows or Linux installer that --platform names. Only "
                "with the owner's explicit yes: read client/crates/vellum_setup/AGENTS.md",
            )
