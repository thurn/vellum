"""Build signed desktop installers and verify a local channel without publishing."""

from __future__ import annotations

import argparse
import hashlib
import re
import shutil
import sys
import zipfile
from dataclasses import replace
from pathlib import Path

from .. import linux_cross, paths, secrets, system, windows_cross
from ..client import packaging, release_build
from . import manifest, minisign, pack_linux, pack_macos, pack_windows, release
from .store import MemoryStore

KEY_SOURCE = "client/crates/vellum_update/src/key.rs"


def embedded_key(r: release.Release, sha: str) -> minisign.PublicKey:
    """The first key is the active release key. The rest are offline backups."""
    source = r.git("show", f"{sha}:{KEY_SOURCE}")
    match = re.search(r'pub const RELEASE_PUBLIC_KEYS:[^=]+=\s*&\[\s*"([^"]+)"', source)
    if not match:
        raise release.Stop(f"cannot find the active release key in {KEY_SOURCE}")
    return minisign.parse_public_key(match[1])


def check_tools(r: release.Release, have: secrets.Secrets) -> None:
    if r.platform == release.MACOS:
        have.require(*pack_macos.SECRETS_KEYS)
        identity = str(have.get("apple_identity"))
        if identity == pack_macos.ADHOC_IDENTITY:
            raise release.Stop("apple_identity must not be ad hoc")
        result = r.runner(
            ["security", "find-identity", "-v", "-p", "codesigning"], r.repo
        )
        if result.returncode or identity not in result.stdout:
            raise release.Stop(
                "apple_identity is not a valid signing identity on this Mac"
            )
        profile = str(have.get("apple_notary_profile"))
        if r.runner(
            ["xcrun", "notarytool", "history", "--keychain-profile", profile], r.repo
        ).returncode:
            raise release.Stop("notarytool could not access apple_notary_profile")
    elif r.platform == pack_windows.PLATFORM:
        pack_windows.Signing(have).check_access()
        if missing := windows_cross.missing():
            raise release.Stop(missing)
    elif missing := linux_cross.missing():
        raise release.Stop(missing)


def windows_host(installer: Path, signing: pack_windows.Signing) -> Path:
    """Check the host from the finished self-extractor, including its Authenticode signature."""
    signing.verify(installer)
    with zipfile.ZipFile(installer) as archive:
        host = Path(archive.extract(pack_windows.INSTALLED_HOST, installer.parent))
    signing.verify(host)
    return host


def local_channel(
    directory: Path,
    built: Path,
    seed: manifest.Manifest,
    offered: list[tuple[str, Path]],
    signer: release.Signer,
    public: minisign.PublicKey,
) -> None:
    """Exercise the channel writer against a fresh in-memory store and check the files on disk."""
    store = MemoryStore()
    hosts = release.upload_host_files(store, offered)
    final = replace(
        seed,
        host=manifest.HostRelease(seed.serial, seed.sha, seed.interface),
        files=tuple(sorted([*seed.files, *hosts], key=lambda entry: entry.path)),
    )
    body = manifest.to_bytes(final)
    signature = signer.sign(body, f"{seed.platform}.json", release.system_clock())
    manifest.write_channel(store, release.CHANNEL, seed.platform, body, signature)
    for key, (data, *_) in store.objects.items():
        path = directory / key
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    channel = directory / manifest.channel_key(
        release.CHANNEL, seed.platform, seed.interface[0]
    )
    body = channel.read_bytes()
    minisign.verify(public, body, Path(f"{channel}.sig").read_bytes())
    if manifest.parse(body) != final:
        raise release.Stop("the local manifest differs from the packaged release")
    (directory / "files").mkdir(exist_ok=True)
    for entry in final.files:
        blob = directory / "files" / entry.sha256
        # The Windows packer already staged the version files.
        if not blob.exists():
            shutil.copyfile(built / entry.path, blob)
        if hashlib.sha256(blob.read_bytes()).hexdigest() != entry.sha256:
            raise release.Stop(f"{entry.path} differs from the signed manifest")


def package(
    r: release.Release,
    sha: str,
    built: Path,
    have: secrets.Secrets,
    signer: release.Signer,
    public: minisign.PublicKey,
) -> Path:
    platform = r.platform
    library = built / manifest.LIBRARY_NAMES[platform]
    interface, save_format = manifest.read_embedded_library_facts(str(library))
    signing = None
    identity = ""
    host = built / release_build.host_name("linux")
    if platform == release.MACOS:
        identity = str(have.get("apple_identity"))
        r.sign_library(built, identity)
    elif platform == pack_windows.PLATFORM:
        signing = pack_windows.Signing(have)
        signing.prepare_library(built)
    else:
        pack_linux.check_glibc("host executable", host.read_bytes())
        pack_linux.check_glibc("game library", library.read_bytes())

    now = r.clock()
    files = release.version_files(built)
    listed = release.entries(built, files)
    seed = manifest.build(
        serial=1,
        sha=sha,
        built_at=release.format_time(now),
        platform=platform,
        interface=interface,
        save_format=save_format,
        files=listed,
        bad=[],
    )
    body = manifest.to_bytes(seed)
    signature = signer.sign(body, f"{platform}.json", now)
    minisign.verify(public, body, signature)
    if platform == release.MACOS:
        installer = r.pack(
            sha, built, body, signature, identity, str(have.get("apple_notary_profile"))
        )
        offered = r.host_files(installer)
    elif signing is not None:
        installer = pack_windows.pack(
            sha, built, body, signature, have=have, library_signed=True
        ).installer
        signing.verify(library)
        host = windows_host(installer, signing)
        offered = [(f"host/{host.name}", host)]
    else:
        installer = pack_linux.pack_deb(sha, built, body).installer
        # The Debian launcher has no platform signer. Keep a detached signature beside it.
        detached = installer.with_suffix(".deb.sig")
        detached.write_bytes(signer.sign(installer.read_bytes(), installer.name, now))
        minisign.verify(public, installer.read_bytes(), detached.read_bytes())
        offered = [(f"host/{host.name}", host)]

    local_channel(installer.parent, built, seed, offered, signer, public)
    return installer


def rehearse(
    r: release.Release,
    sha: str,
    have: secrets.Secrets,
    signer: release.Signer,
    public: minisign.PublicKey,
) -> None:
    r.root.mkdir(parents=True, exist_ok=True)
    output = r.root / "rehearse"
    with system.file_lock(r.root / "publish.lock"), packaging.staging(output) as stage:
        tree = release.prepare_tree(r, sha)
        release.prepare_fonts(r, tree)
        built = stage / "built"
        release.default_build(sha, tree, built, r.platform)
        installer = package(r, sha, built, have, signer, public)
        digest = hashlib.sha256(installer.read_bytes()).hexdigest()
        result = output / installer.relative_to(stage)
    r.step(
        f"{r.platform}: verified installer {result} sha256 {digest} and signed manifest"
    )


def command(args: argparse.Namespace) -> int:
    try:
        targets = list(
            dict.fromkeys(
                platform
                for requested in args.platform or [release.ALL_PLATFORMS]
                for platform in release.target_platforms(requested, rehearsal=True)
            )
        )
        have = secrets.load()
        signer = release.Signer(release.secret_key(Path(have.get("manifest_key_path"))))
        cache = paths.cache_root()
        first = release.Release(targets[0], cache)
        sha = release.resolve_commit(first, args.commit)
        public = embedded_key(first, sha)
        if signer.secret.public() != public:
            raise release.Stop(
                "the manifest signing key does not match the embedded release key"
            )
    except (
        release.Stop,
        secrets.NotConfigured,
        secrets.SecretsError,
        OSError,
        minisign.FormatError,
    ) as error:
        print(f"publish rehearse: {error}", file=sys.stderr)
        return 1

    failed = False
    for platform in targets:
        r = release.Release(platform, cache)
        try:
            check_tools(r, have)
            r.step(f"{platform}: ready for {sha}")
            if not args.check:
                rehearse(r, sha, have, signer, public)
        except (
            release.Stop,
            release_build.Refused,
            secrets.NotConfigured,
            secrets.SecretsError,
            manifest.ManifestError,
            manifest.Refused,
            minisign.FormatError,
            pack_macos.PackError,
            pack_linux.PackError,
            pack_windows.PackError,
            OSError,
            zipfile.BadZipFile,
            KeyError,
        ) as error:
            print(f"publish rehearse: {platform}: {error}", file=sys.stderr)
            failed = True
    return int(failed)


def register(verbs: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    parser = verbs.add_parser(
        "rehearse", help="sign and verify local desktop installers without publishing"
    )
    parser.add_argument(
        "--platform",
        choices=(*manifest.PLATFORMS, release.ALL_PLATFORMS),
        action="append",
        help="repeat to select several targets (default all supported desktops)",
    )
    parser.add_argument(
        "--commit", default="HEAD", help="local commit to build (default HEAD)"
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="check keys, signing access and toolchains without building",
    )
    parser.set_defaults(func=command)
