"""Packages and verifies the Linux release tarball (`vellum-<commit>-linux-x64.tar.gz`).

The archive holds a top-level `vellum/` directory with executable `vellum_desktop` and `seed/`
containing `libvellum_game.so`, the base version files, `manifest.json`, and `manifest.sig`,
matching `vellum_desktop::library::seed_anchor`.
"""

from __future__ import annotations

import gzip
import hashlib
import io
import json
import os
import re
import struct
import tarfile
import tempfile
from dataclasses import dataclass
from pathlib import Path

from .. import linux_cross
from ..client import linux_notices, release_build
from . import manifest

PLATFORM: str = "linux-x64"
TOP_DIR: str = "vellum"
LAUNCHER_NAME: str = "vellum_linux_launcher"
DEB_BIN_PATH: str = "./usr/bin/vellum"
DEB_DESKTOP_PATH: str = "./usr/share/applications/vellum.desktop"
DEB_ICON_PATH: str = "./usr/share/icons/hicolor/256x256/apps/vellum.png"
DEB_COPYRIGHT_PATH: str = "./usr/share/doc/vellum/copyright"
DEB_DEPENDS: str = (
    "libc6 (>= 2.31), libudev1, libasound2t64 | libasound2, "
    "libvulkan1 | libgl1, libx11-6, libxkbcommon0, libwayland-client0, zenity | kdialog"
)
_AR_MAGIC: bytes = b"!<arch>\n"
_DEBIAN_BINARY: bytes = b"2.0\n"
_DESKTOP_ENTRY: bytes = (
    "[Desktop Entry]\n"
    "Type=Application\n"
    "Name=Vellum\n"
    "Exec=/usr/bin/vellum %u\n"
    "Icon=vellum\n"
    "Categories=Game;StrategyGame;\n"
    "Terminal=false\n"
).encode("utf-8")
_HEX40: re.Pattern[str] = re.compile(r"[0-9a-f]{40}")


class PackError(Exception):
    """Packaging or archive layout validation failed."""


_GLIBC_VERSION: re.Pattern[bytes] = re.compile(rb"GLIBC_(\d+)\.(\d+)(?:\.(\d+))?")
_SHT_GNU_VERNEED = 0x6FFFFFFE


def max_glibc_version(data: bytes) -> tuple[int, ...] | None:
    """The highest `GLIBC_x.y` symbol version that the little-endian 64-bit ELF file `data`
    requires, read from its `.gnu.version_r` (`SHT_GNU_verneed`) section, or `None` when it needs
    none. Raises `PackError` for anything that is not such a file.

    The section is a chain of `Elf64_Verneed` records (one per needed library), each with a chain
    of `Elf64_Vernaux` records (one per needed version), whose `vna_name` indexes the string table
    that the section's `sh_link` names. See `elf(5)` and the "Symbol Versioning" chapter of the
    Linux Standard Base Core Specification.
    """
    if data[:4] != b"\x7fELF" or len(data) < 64:
        raise PackError("not an ELF file")
    if data[4] != 2 or data[5] != 1:
        raise PackError("only little-endian 64-bit ELF files are supported")
    try:
        shoff: int = struct.unpack_from("<Q", data, 0x28)[0]
        shentsize: int = struct.unpack_from("<H", data, 0x3A)[0]
        shnum: int = struct.unpack_from("<H", data, 0x3C)[0]

        def section(index: int) -> tuple[int, int, int, int]:
            # `sh_type`, `sh_offset`, `sh_size`, `sh_link` of section header `index`.
            base = shoff + index * shentsize
            kind = struct.unpack_from("<I", data, base + 4)[0]
            offset, size = struct.unpack_from("<QQ", data, base + 0x18)
            link = struct.unpack_from("<I", data, base + 0x28)[0]
            return kind, offset, size, link

        newest: tuple[int, ...] | None = None
        for index in range(shnum):
            kind, offset, size, link = section(index)
            if kind != _SHT_GNU_VERNEED:
                continue
            strings = section(link)[1]
            entry = offset
            while True:
                _, count, _, aux, following = struct.unpack_from("<HHIII", data, entry)
                aux_at = entry + aux
                for _ in range(count):
                    name, next_aux = struct.unpack_from("<II", data, aux_at + 8)
                    end = data.index(b"\0", strings + name)
                    found = _GLIBC_VERSION.fullmatch(data[strings + name : end])
                    if found:
                        version = tuple(int(g) for g in found.groups() if g)
                        newest = version if newest is None else max(newest, version)
                    aux_at += next_aux
                if following == 0:
                    break
                entry += following
        return newest
    except (struct.error, ValueError) as error:
        raise PackError(f"malformed ELF file: {error}") from error


def check_glibc(label: str, data: bytes) -> None:
    """Refuses a binary that needs a newer glibc than `linux_cross.GLIBC`, which an installed host
    cannot be rebuilt to fix."""
    try:
        needed = max_glibc_version(data)
    except PackError as error:
        raise PackError(f"{label}: {error}") from error
    if needed is not None and needed > linux_cross.GLIBC:
        raise PackError(
            f"{label} needs GLIBC_{'.'.join(map(str, needed))}, newer than"
            f" GLIBC_{linux_cross.GLIBC_TEXT}: build it with `release_build`, which links"
            " against the older glibc (`just linux-setup` installs its tools)"
        )


@dataclass(frozen=True)
class Package:
    """The Linux release tarball and the archive member paths it holds."""

    installer: Path
    files: tuple[str, ...]


def _add_dir(tar: tarfile.TarFile, arcname: str) -> None:
    info = tarfile.TarInfo(name=arcname)
    info.type = tarfile.DIRTYPE
    info.mode = 0o755
    info.uid = 0
    info.gid = 0
    info.uname = ""
    info.gname = ""
    info.mtime = 0
    tar.addfile(info)


def _add_bytes(tar: tarfile.TarFile, arcname: str, data: bytes, mode: int) -> None:
    info = tarfile.TarInfo(name=arcname)
    info.type = tarfile.REGTYPE
    info.size = len(data)
    info.mode = mode
    info.uid = 0
    info.gid = 0
    info.uname = ""
    info.gname = ""
    info.mtime = 0
    tar.addfile(info, io.BytesIO(data))


def _collect_entries(
    commit: str,
    built: Path,
    manifest_bytes: bytes,
    signature: bytes,
) -> list[tuple[str, bytes, int]]:
    """Collects `(archive_path, content, mode)` for every regular file in the tarball."""
    parsed = manifest.parse(manifest_bytes)
    if parsed.sha != commit:
        raise PackError(
            f"manifest commit {parsed.sha} does not match requested commit {commit}"
        )
    if parsed.platform != PLATFORM:
        raise PackError(
            f"manifest platform {parsed.platform!r} does not match {PLATFORM!r}"
        )

    host_name = release_build.host_name("linux")
    lib_name = release_build.library_name("linux")
    host_src = built / host_name
    lib_src = built / lib_name
    for label, path in (("host executable", host_src), ("game library", lib_src)):
        if not path.is_file():
            raise PackError(f"missing {label}: {path}")

    _ = signature  # Thin tarballs do not bundle seed/manifest.sig.
    host_bytes = host_src.read_bytes()
    lib_bytes = lib_src.read_bytes()
    check_glibc("host executable", host_bytes)
    check_glibc("game library", lib_bytes)

    host_version = json.dumps(
        {"serial": parsed.serial, "commit": commit}, sort_keys=True
    ).encode("utf-8")
    entries: dict[str, tuple[bytes, int]] = {
        f"{TOP_DIR}/{host_name}": (host_bytes, 0o755),
        f"{TOP_DIR}/host-version.json": (host_version, 0o644),
    }

    return [(path, *entries[path]) for path in sorted(entries)]


def _parent_dirs(file_paths: list[str]) -> list[str]:
    """Every unique directory path needed for `file_paths`, sorted shallowest first."""
    dirs: set[str] = set()
    for path in file_paths:
        parts = path.split("/")
        for i in range(1, len(parts)):
            dirs.add("/".join(parts[:i]))
    return sorted(dirs)


def validate_archive(archive: Path, expected_files: set[str]) -> None:
    """Verifies that `archive` is a valid `vellum/` tarball matching `expected_files`."""
    host_member = f"{TOP_DIR}/{release_build.host_name('linux')}"
    found_files: set[str] = set()
    saw_executable_host = False

    try:
        with tarfile.open(archive, "r:gz") as tar:
            for member in tar.getmembers():
                parts = member.name.split("/")
                if member.name.startswith("/") or ".." in parts or parts[0] != TOP_DIR:
                    raise PackError(f"unexpected archive path: {member.name}")
                if member.issym() or member.islnk():
                    raise PackError(f"archive must not contain links: {member.name}")
                if member.isfile():
                    found_files.add(member.name)
                    if member.name == host_member:
                        if member.mode & 0o111 == 0:
                            raise PackError(
                                f"host executable is not executable: {member.name}"
                            )
                        saw_executable_host = True
    except (tarfile.TarError, OSError) as error:
        raise PackError(f"invalid archive {archive}: {error}") from error

    if not saw_executable_host:
        raise PackError(f"missing host executable in archive: {host_member}")
    if found_files != expected_files:
        missing = sorted(expected_files - found_files)
        extra = sorted(found_files - expected_files)
        raise PackError(f"archive layout mismatch (missing={missing}, extra={extra})")


def pack(
    commit: str,
    built: Path,
    manifest_bytes: bytes,
    signature: bytes,
    *,
    out_dir: Path | None = None,
) -> Package:
    """Writes a deterministic `vellum-<commit>-linux-x64.tar.gz` and validates its layout."""
    if not _HEX40.fullmatch(commit):
        raise PackError(f"{commit!r} is not a 40-character lowercase hex commit")

    file_entries = _collect_entries(commit, built, manifest_bytes, signature)
    file_paths = [path for path, _, _ in file_entries]
    dirs = _parent_dirs(file_paths)

    target_dir = out_dir or (built.parent / "package")
    target_dir.mkdir(parents=True, exist_ok=True)
    tar_path = target_dir / f"vellum-{commit}-{PLATFORM}.tar.gz"

    with tempfile.NamedTemporaryFile(
        prefix=".vellum-linux-", suffix=".tar.gz", dir=target_dir, delete=False
    ) as tmp:
        tmp_path = Path(tmp.name)

    try:
        with tmp_path.open("wb") as raw_out:
            with gzip.GzipFile(
                filename="", mode="wb", fileobj=raw_out, mtime=0
            ) as gz_out:
                with tarfile.open(
                    fileobj=gz_out, mode="w", format=tarfile.PAX_FORMAT
                ) as tar:
                    for directory in dirs:
                        _add_dir(tar, directory)
                    for path, data, mode in file_entries:
                        _add_bytes(tar, path, data, mode)
        validate_archive(tmp_path, set(file_paths))
        os.replace(tmp_path, tar_path)
    finally:
        if tmp_path.exists():
            tmp_path.unlink()

    return Package(installer=tar_path, files=tuple(file_paths))


def _tar_gz_bytes(file_entries: list[tuple[str, bytes, int]]) -> bytes:
    """Builds a deterministic gzipped PAX tar archive from `(arcname, data, mode)` entries."""
    dirs = _parent_dirs([path for path, _, _ in file_entries])
    buf = io.BytesIO()
    with gzip.GzipFile(filename="", mode="wb", fileobj=buf, mtime=0) as gz_out:
        with tarfile.open(fileobj=gz_out, mode="w", format=tarfile.PAX_FORMAT) as tar:
            for directory in dirs:
                _add_dir(tar, directory)
            for path, data, mode in file_entries:
                _add_bytes(tar, path, data, mode)
    return buf.getvalue()


def _ar_pack(members: list[tuple[str, bytes]]) -> bytes:
    """Packs `(name, data)` members into a deterministic Unix `ar` archive."""
    out = bytearray(_AR_MAGIC)
    for name, data in members:
        if len(name) > 16 or not name.isascii():
            raise PackError(f"invalid ar member name: {name!r}")
        header = (
            f"{name:<16}"
            f"{'0':<12}"
            f"{'0':<6}"
            f"{'0':<6}"
            f"{'100644':<8}"
            f"{len(data):<10}"
            "`\n"
        ).encode("ascii")
        if len(header) != 60:
            raise PackError(f"unexpected ar header length {len(header)} for {name!r}")
        out.extend(header)
        out.extend(data)
        if len(data) % 2 == 1:
            out.extend(b"\n")
    return bytes(out)


def _ar_unpack(raw: bytes) -> list[tuple[str, bytes]]:
    """Parses a Unix `ar` archive into `(name, data)` pairs."""
    if not raw.startswith(_AR_MAGIC):
        raise PackError("invalid deb archive: missing ar magic")
    members: list[tuple[str, bytes]] = []
    pos = len(_AR_MAGIC)
    while pos < len(raw):
        if pos + 60 > len(raw):
            raise PackError("invalid deb archive: truncated ar header")
        header = raw[pos : pos + 60]
        if header[58:60] != b"`\n":
            raise PackError("invalid deb archive: malformed ar header magic")
        try:
            name = header[0:16].decode("ascii").rstrip(" ").rstrip("/")
            size = int(header[48:58].decode("ascii").strip())
        except (UnicodeDecodeError, ValueError) as error:
            raise PackError(
                f"invalid deb archive: malformed ar header: {error}"
            ) from error
        if size < 0:
            raise PackError(f"invalid deb archive: negative member size {size}")
        pos += 60
        if pos + size > len(raw):
            raise PackError(f"invalid deb archive: truncated member {name!r}")
        body = raw[pos : pos + size]
        pos += size
        if size % 2 == 1:
            if pos >= len(raw) or raw[pos : pos + 1] != b"\n":
                raise PackError(f"invalid deb archive: missing padding after {name!r}")
            pos += 1
        members.append((name, body))
    return members


def _read_deb_tar(raw: bytes, label: str) -> dict[str, tuple[bytes, int]]:
    """Extracts regular files from a `.deb` tar.gz member, validating paths and disallowing links."""
    files: dict[str, tuple[bytes, int]] = {}
    try:
        with tarfile.open(fileobj=io.BytesIO(raw), mode="r:gz") as tar:
            for member in tar.getmembers():
                parts = member.name.split("/")
                if member.name.startswith("/") or ".." in parts or parts[0] != ".":
                    raise PackError(f"unexpected path in {label}: {member.name}")
                if member.issym() or member.islnk():
                    raise PackError(f"{label} must not contain links: {member.name}")
                if member.isfile():
                    extracted = tar.extractfile(member)
                    if extracted is None:
                        raise PackError(f"failed to read {member.name} from {label}")
                    files[member.name] = (extracted.read(), member.mode)
    except (tarfile.TarError, OSError) as error:
        raise PackError(f"invalid {label}: {error}") from error
    return files


def _parse_control(raw: bytes) -> dict[str, str]:
    """Parses a single-stanza Debian `control` file into field -> value."""
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError as error:
        raise PackError(f"control file is not UTF-8: {error}") from error
    fields: dict[str, str] = {}
    for line in text.splitlines():
        if not line:
            continue
        if ":" not in line:
            raise PackError(f"malformed control line: {line!r}")
        key, value = line.split(":", 1)
        fields[key.strip()] = value.strip()
    return fields


def validate_deb(deb_path: Path) -> None:
    """Verifies that `deb_path` is a valid Vellum `.deb` package."""
    try:
        raw = deb_path.read_bytes()
    except OSError as error:
        raise PackError(f"cannot read deb {deb_path}: {error}") from error

    members = _ar_unpack(raw)
    names = [name for name, _ in members]
    expected_ar = ["debian-binary", "control.tar.gz", "data.tar.gz"]
    if names != expected_ar:
        raise PackError(f"unexpected deb member order: {names!r}")

    if members[0][1] != _DEBIAN_BINARY:
        raise PackError(f"unexpected debian-binary content: {members[0][1]!r}")

    control_files = _read_deb_tar(members[1][1], "control.tar.gz")
    if set(control_files) != {"./control", "./md5sums"}:
        raise PackError(
            f"unexpected files in control.tar.gz: {sorted(control_files)!r}"
        )

    fields = _parse_control(control_files["./control"][0])
    required_fields = (
        "Package",
        "Version",
        "Section",
        "Priority",
        "Architecture",
        "Maintainer",
        "Depends",
        "Installed-Size",
        "Homepage",
        "Description",
    )
    for key in required_fields:
        if not fields.get(key):
            raise PackError(f"missing or empty control field: {key}")
    if fields["Package"] != "vellum":
        raise PackError(f"unexpected Package field: {fields['Package']!r}")
    if fields["Architecture"] != "amd64":
        raise PackError(f"unexpected Architecture field: {fields['Architecture']!r}")
    if not fields["Installed-Size"].isdigit() or int(fields["Installed-Size"]) <= 0:
        raise PackError(f"invalid Installed-Size field: {fields['Installed-Size']!r}")

    data_files = _read_deb_tar(members[2][1], "data.tar.gz")
    expected_data = {
        DEB_BIN_PATH,
        DEB_COPYRIGHT_PATH,
        DEB_DESKTOP_PATH,
        DEB_ICON_PATH,
    }
    if set(data_files) != expected_data:
        missing = sorted(expected_data - set(data_files))
        extra = sorted(set(data_files) - expected_data)
        raise PackError(f"deb data layout mismatch (missing={missing}, extra={extra})")

    launcher_bytes, launcher_mode = data_files[DEB_BIN_PATH]
    if launcher_mode & 0o111 == 0:
        raise PackError(f"launcher is not executable: {DEB_BIN_PATH}")
    check_glibc("linux launcher", launcher_bytes)

    icon_bytes, _ = data_files[DEB_ICON_PATH]
    if not icon_bytes.startswith(b"\x89PNG\r\n\x1a\n"):
        raise PackError(f"launcher icon is not a PNG: {DEB_ICON_PATH}")

    if not data_files[DEB_COPYRIGHT_PATH][0].strip():
        raise PackError(f"empty license notices: {DEB_COPYRIGHT_PATH}")

    try:
        md5_lines = control_files["./md5sums"][0].decode("utf-8").splitlines()
    except UnicodeDecodeError as error:
        raise PackError(f"md5sums is not UTF-8: {error}") from error

    recorded_md5: dict[str, str] = {}
    for line in md5_lines:
        if not line:
            continue
        parts = line.split("  ", 1)
        if len(parts) != 2 or len(parts[0]) != 32:
            raise PackError(f"malformed md5sums line: {line!r}")
        recorded_md5[parts[1]] = parts[0]

    actual_md5 = {
        path.removeprefix("./"): hashlib.md5(content).hexdigest()
        for path, (content, _) in data_files.items()
    }
    if recorded_md5 != actual_md5:
        raise PackError("md5sums mismatch against data.tar.gz")


def pack_deb(
    commit: str,
    built: Path,
    manifest_bytes: bytes,
    *,
    out_dir: Path | None = None,
) -> Package:
    """Writes a deterministic `vellum-<commit>-linux-x64.deb` and validates its layout."""
    if not _HEX40.fullmatch(commit):
        raise PackError(f"{commit!r} is not a 40-character lowercase hex commit")

    parsed = manifest.parse(manifest_bytes)
    if parsed.sha != commit:
        raise PackError(
            f"manifest commit {parsed.sha} does not match requested commit {commit}"
        )
    if parsed.platform != PLATFORM:
        raise PackError(
            f"manifest platform {parsed.platform!r} does not match {PLATFORM!r}"
        )

    launcher_src = built / LAUNCHER_NAME
    if not launcher_src.is_file():
        raise PackError(f"missing linux launcher: {launcher_src}")
    launcher_bytes = launcher_src.read_bytes()
    check_glibc("linux launcher", launcher_bytes)

    copyright_src = built / release_build.LINUX_COPYRIGHT
    if not copyright_src.is_file():
        raise PackError(f"missing launcher license notices: {copyright_src}")

    icon_bytes = release_build.LINUX_ICON.read_bytes()

    data_entries: list[tuple[str, bytes, int]] = sorted(
        [
            (DEB_BIN_PATH, launcher_bytes, 0o755),
            (DEB_COPYRIGHT_PATH, copyright_src.read_bytes(), 0o644),
            (DEB_DESKTOP_PATH, _DESKTOP_ENTRY, 0o644),
            (DEB_ICON_PATH, icon_bytes, 0o644),
        ],
        key=lambda item: item[0],
    )

    installed_kib = max(
        1, (sum(len(content) for _, content, _ in data_entries) + 1023) // 1024
    )
    control_bytes = (
        f"Package: vellum\n"
        f"Version: 0.1.{parsed.serial}+{commit[:12]}\n"
        f"Section: games\n"
        f"Priority: optional\n"
        f"Architecture: amd64\n"
        f"Maintainer: Vellum <releases@playvellum.com>\n"
        f"Depends: {DEB_DEPENDS}\n"
        f"Installed-Size: {installed_kib}\n"
        f"Homepage: {linux_notices.HOMEPAGE}\n"
        f"Description: Vellum - Magic: The Gathering tabletop client and AI\n"
    ).encode("utf-8")

    md5sums_bytes = "".join(
        f"{hashlib.md5(content).hexdigest()}  {path.removeprefix('./')}\n"
        for path, content, _ in data_entries
    ).encode("utf-8")

    control_entries: list[tuple[str, bytes, int]] = [
        ("./control", control_bytes, 0o644),
        ("./md5sums", md5sums_bytes, 0o644),
    ]

    deb_bytes = _ar_pack(
        [
            ("debian-binary", _DEBIAN_BINARY),
            ("control.tar.gz", _tar_gz_bytes(control_entries)),
            ("data.tar.gz", _tar_gz_bytes(data_entries)),
        ]
    )

    target_dir = out_dir or (built.parent / "package")
    target_dir.mkdir(parents=True, exist_ok=True)
    deb_path = target_dir / f"vellum-{commit}-{PLATFORM}.deb"

    with tempfile.NamedTemporaryFile(
        prefix=".vellum-linux-", suffix=".deb", dir=target_dir, delete=False
    ) as tmp:
        tmp_path = Path(tmp.name)

    try:
        tmp_path.write_bytes(deb_bytes)
        validate_deb(tmp_path)
        os.replace(tmp_path, deb_path)
    finally:
        if tmp_path.exists():
            tmp_path.unlink()

    return Package(
        installer=deb_path,
        files=tuple(path for path, _, _ in data_entries),
    )
