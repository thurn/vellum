"""Building the Linux release against an old glibc.

A Linux binary needs at least the glibc of the machine that linked it, and an installed host
cannot be rebuilt by an update, so a host built on a current Ubuntu would fail on Debian stable or
an older Ubuntu LTS with "GLIBC_2.xx not found". `cargo zigbuild` links with Zig's C compiler,
which accepts a glibc version in the target (`x86_64-unknown-linux-gnu.2.31`) and links against
that version's symbols. The release build (`client.release_build`) uses it, and `publish.pack_linux`
refuses a binary that still needs a newer glibc. `just linux-setup` installs the tools and a
sysroot with the target's libudev and ALSA packages without sudo.
"""

from __future__ import annotations

import argparse
import hashlib
import io
import os
import platform
import shutil
import subprocess
import sys
import tarfile
import tempfile
import urllib.request
from pathlib import Path
from typing import BinaryIO

from . import paths, system

TARGET = "x86_64-unknown-linux-gnu"
# Ubuntu 20.04's glibc, the oldest the release supports.
GLIBC: tuple[int, int] = (2, 31)
GLIBC_TEXT: str = ".".join(map(str, GLIBC))
# The target Cargo builds for: Zig reads the glibc version after the last dot.
ZIG_TARGET: str = f"{TARGET}.{GLIBC_TEXT}"
SETUP_COMMAND = "just linux-setup"

# `cargo install --locked cargo-zigbuild` at this version.
ZIGBUILD_VERSION = "0.24.1"

# The official Zig release, checked against the SHA-256 that ziglang.org publishes for it.
ZIG_VERSION = "0.15.1"
ZIG_RELEASE = "https://ziglang.org/download"
ZIG_ARCHIVES: dict[str, tuple[str, str]] = {
    "x86_64-linux": (
        "zig-x86_64-linux-0.15.1.tar.xz",
        "c61c5da6edeea14ca51ecd5e4520c6f4189ef5250383db33d01848293bfafe05",
    ),
    "aarch64-linux": (
        "zig-aarch64-linux-0.15.1.tar.xz",
        "bb4a8d2ad735e7fba764c497ddf4243cb129fece4148da3222a7046d3f1f19fe",
    ),
    "aarch64-macos": (
        "zig-aarch64-macos-0.15.1.tar.xz",
        "c4bd624d901c1268f2deb9d8eb2d86a2f8b97bafa3f118025344242da2c54d7b",
    ),
    "x86_64-macos": (
        "zig-x86_64-macos-0.15.1.tar.xz",
        "9919392e0287cccc106dfbcbb46c7c1c3fa05d919567bb58d7eb16bca4116184",
    ),
}


# Paths and SHA-256 digests from Ubuntu's focal/main amd64 release index.
UBUNTU_POOL = "https://archive.ubuntu.com/ubuntu/pool/main"
SYSROOT_PACKAGES: tuple[tuple[str, str], ...] = (
    (
        "s/systemd/libudev1_245.4-4ubuntu3_amd64.deb",
        "ba6167777e012a638120a913c9d2d74c4b5346114d558d47c055fbf94cf6408d",
    ),
    (
        "s/systemd/libudev-dev_245.4-4ubuntu3_amd64.deb",
        "ee7f1d80a984f62669f7b4ae77522afbb4b5ba38e59b0db11806a867bc2a69cb",
    ),
    (
        "a/alsa-lib/libasound2_1.2.2-2.1_amd64.deb",
        "796e8aeb6e1bbca8f2528c86516e6aa26fdfe0e4178672d8a8885c001e9df47d",
    ),
    (
        "a/alsa-lib/libasound2-dev_1.2.2-2.1_amd64.deb",
        "df7a3b0d1a1b1b77ab954552f0c17da502c5104f1ca1204634751d0e4535108a",
    ),
)
PKGCONFIG: Path = Path("usr/lib/x86_64-linux-gnu/pkgconfig")
SYSROOT_FILES: tuple[Path, ...] = (
    PKGCONFIG / "alsa.pc",
    PKGCONFIG / "libudev.pc",
    Path("lib/x86_64-linux-gnu/libudev.so"),
    Path("usr/lib/x86_64-linux-gnu/libasound.so"),
    Path("usr/include/libudev.h"),
    Path("usr/include/alsa/asoundlib.h"),
)


def zig_root() -> Path:
    """Where a downloaded Zig is unpacked."""
    return paths.cache_root() / "zig" / ZIG_VERSION


def zig_bin() -> Path | None:
    """The folder to put first on `PATH` for `zig`: the empty path when `zig` is already there, the
    downloaded release's folder otherwise, `None` when there is none."""
    if shutil.which("zig"):
        return Path()
    if (zig_root() / "zig").is_file():
        return zig_root()
    return None


def have_zigbuild() -> bool:
    executable = shutil.which("cargo-zigbuild")
    if executable is None:
        return False
    found = subprocess.run(
        [executable, "--version"], capture_output=True, text=True, check=False
    )
    return (
        found.returncode == 0
        and found.stdout.strip() == f"cargo-zigbuild {ZIGBUILD_VERSION}"
    )


def have_target() -> bool:
    installed = subprocess.run(
        ["rustup", "target", "list", "--installed"],
        cwd=paths.REPO,
        capture_output=True,
        text=True,
        check=False,
    )
    return TARGET in installed.stdout.split()


def missing() -> str | None:
    """What the Linux release build lacks, as a message that names the command that provides it,
    or `None` when it has everything."""
    lacking = []
    if not have_target():
        lacking.append(f"the Rust target {TARGET}")
    if not have_zigbuild():
        lacking.append(f"cargo-zigbuild {ZIGBUILD_VERSION}")
    if zig_bin() is None:
        lacking.append("zig")
    if not _sysroot_ready(sysroot()):
        lacking.append("the focal Linux sysroot")
    hints = [f"Run `{SETUP_COMMAND}`."] if lacking else []
    if shutil.which("pkg-config") is None:
        lacking.append("pkg-config")
        hints.insert(0, _pkg_config_hint())
    if lacking:
        return f"cannot build the Linux release: missing {'; '.join(lacking)}. {' '.join(hints)}"
    return None


def environment(base: dict[str, str] | None = None) -> dict[str, str]:
    """Use Zig and restrict pkg-config's search to the Linux target's packages."""
    env = dict(os.environ if base is None else base)
    folder = zig_bin()
    if folder is not None and folder != Path():
        env["PATH"] = f"{folder}{os.pathsep}{env.get('PATH', '')}"
    root = sysroot()
    pc = str(root / PKGCONFIG)
    # pkg-config prefixes the paths in Ubuntu's .pc files with this sysroot. LIBDIR
    # replaces the host's default search directories even when a package is absent.
    env.update(
        PKG_CONFIG_ALLOW_CROSS="1",
        PKG_CONFIG_SYSROOT_DIR=str(root),
        PKG_CONFIG_PATH=pc,
        PKG_CONFIG_LIBDIR=pc,
    )
    return env


def cargo_command(subcommand: str) -> list[str]:
    """Starts a Cargo command that links against glibc `GLIBC_TEXT`."""
    # The standalone executable uses `zigbuild` for `build` and exposes `rustc` separately.
    command = "zigbuild" if subcommand == "build" else subcommand
    return ["cargo-zigbuild", command, "--target", ZIG_TARGET]


def archive_name() -> tuple[str, str] | None:
    machine = platform.machine().lower().replace("amd64", "x86_64")
    machine = machine.replace("arm64", "aarch64")
    system_name = "macos" if sys.platform == "darwin" else "linux"
    return ZIG_ARCHIVES.get(f"{machine}-{system_name}")


def _sha256(file: Path) -> str:
    with file.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def sysroot() -> Path:
    """The shared cache of packages for the Linux release's target."""
    return (paths.cache_root() / "linux-sysroot").absolute()


def _package_stamp() -> bytes:
    return ("\n".join(digest for _, digest in SYSROOT_PACKAGES) + "\n").encode("ascii")


def _sysroot_ready(root: Path) -> bool:
    stamp = root / ".packages"
    return (
        stamp.is_file()
        and stamp.read_bytes() == _package_stamp()
        and all((root / file).is_file() for file in SYSROOT_FILES)
    )


def _pkg_config_hint() -> str:
    if sys.platform == "darwin":
        return "Install pkg-config with `brew install pkgconf`."
    return "Install pkg-config with your system package manager."


def extract_deb(stream: BinaryIO, root: Path) -> None:
    """Extract the data tarball from an Ubuntu .deb's ar members."""
    if stream.read(8) != b"!<arch>\n":
        raise ValueError("invalid .deb ar signature")
    while header := stream.read(60):
        if len(header) != 60 or header[58:] != b"`\n":
            raise ValueError("invalid .deb ar member header")
        name = header[:16].rstrip(b" /")
        size = int(header[48:58])
        if size < 0:
            raise ValueError("invalid .deb ar member size")
        body = stream.read(size + size % 2)
        if len(body) != size + size % 2:
            raise ValueError("truncated .deb ar member")
        if name == b"data.tar" or name.startswith(b"data.tar."):
            with tarfile.open(fileobj=io.BytesIO(body[:size])) as tar:
                tar.extractall(root, filter="data")
            return
    raise ValueError(".deb has no data tarball")


def _install_sysroot(root: Path) -> None:
    """Verify and extract all packages before publishing the sysroot to other builds."""
    with tempfile.TemporaryDirectory(dir=root.parent) as scratch:
        unpacked = Path(scratch) / "unpacked"
        for path, expected in SYSROOT_PACKAGES:
            file = Path(scratch) / Path(path).name
            print(f"linux-setup: downloading {file.name} into {root}")
            urllib.request.urlretrieve(f"{UBUNTU_POOL}/{path}", file)
            actual = _sha256(file)
            if actual != expected:
                raise ValueError(
                    f"{file.name} has SHA-256 {actual}, expected {expected}"
                )
            with file.open("rb") as stream:
                extract_deb(stream, unpacked)
        (unpacked / ".packages").write_bytes(_package_stamp())
        if not _sysroot_ready(unpacked):
            raise ValueError(
                "the focal packages did not supply the expected sysroot files"
            )
        if root.exists():
            shutil.rmtree(root)
        unpacked.rename(root)


def download_zig() -> int:
    """Unpacks the official Zig release into the cache, after checking its SHA-256."""
    archive = archive_name()
    if archive is None:
        print(f"linux-setup: install zig for {platform.machine()}", file=sys.stderr)
        return 1
    name, expected = archive
    root = zig_root()
    root.parent.mkdir(parents=True, exist_ok=True)
    print(f"linux-setup: downloading {name} into {root}")
    with tempfile.TemporaryDirectory(dir=root.parent) as scratch:
        file = Path(scratch) / name
        urllib.request.urlretrieve(f"{ZIG_RELEASE}/{ZIG_VERSION}/{name}", file)
        actual = _sha256(file)
        if actual != expected:
            print(f"linux-setup: {name} has SHA-256 {actual}", file=sys.stderr)
            return 1
        unpacked = Path(scratch) / "unpacked"
        with tarfile.open(file) as tar:
            tar.extractall(unpacked, filter="data")
        # The archive holds one folder, named for the release.
        (inner,) = unpacked.iterdir()
        shutil.rmtree(root, ignore_errors=True)
        inner.rename(root)
    return 0


def setup(_args: argparse.Namespace) -> int:
    """Install the Rust target, cargo-zigbuild, Zig and the Linux sysroot without sudo."""
    if shutil.which("pkg-config") is None:
        print(f"linux-setup: {_pkg_config_hint()}", file=sys.stderr)
        return 1
    if not have_target():
        print(f"linux-setup: rustup target add {TARGET}")
        code = subprocess.run(
            ["rustup", "target", "add", TARGET], cwd=paths.REPO, check=False
        ).returncode
        if code != 0:
            return code
    if not have_zigbuild():
        print(f"linux-setup: cargo install --locked cargo-zigbuild@{ZIGBUILD_VERSION}")
        code = subprocess.run(
            ["cargo", "install", "--locked", f"cargo-zigbuild@{ZIGBUILD_VERSION}"],
            cwd=paths.REPO,
            check=False,
        ).returncode
        if code != 0:
            return code
    if zig_bin() is None:
        code = download_zig()
        if code != 0:
            return code
    root = sysroot()
    try:
        with system.file_lock(root.with_suffix(".lock")):
            if not _sysroot_ready(root):
                _install_sysroot(root)
    except (OSError, ValueError, tarfile.TarError) as error:
        print(f"linux-setup: {error}", file=sys.stderr)
        return 1
    print("linux-setup: Linux release build ready")
    return 0


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = sub.add_parser(
        "linux-setup",
        help="install tools and a sysroot for the glibc 2.31 Linux release (no sudo)",
    )
    p.set_defaults(func=setup)
