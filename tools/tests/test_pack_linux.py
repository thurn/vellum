"""Tests for `pack_linux`: tarball layout, determinism, and validation."""

from __future__ import annotations

import hashlib
import io
import json
import struct
import tarfile
from pathlib import Path

import pytest

from vellum_tools.client import release_build
from vellum_tools.publish import manifest, pack_linux
from vellum_tools.publish.manifest import FileEntry

COMMIT = "b" * 40
NOTICES = b"License: Apache-2.0\n"
SIGNATURE = b"untrusted comment: test\nRWtest\ntrusted comment: test\nRWsig\n"


def elf_needing(*versions: str, libs: int = 1) -> bytes:
    """A minimal little-endian 64-bit ELF file whose `.gnu.version_r` section needs the given
    version names (`GLIBC_2.31`), split across `libs` needed libraries."""
    strings = b"\0"
    offsets = {}
    for name in ("libc.so.6", *versions):
        offsets[name] = len(strings)
        strings += name.encode() + b"\0"
    groups = [versions[i::libs] for i in range(libs)]
    verneed = b""
    for n, group in enumerate(groups):
        aux = b""
        for k, name in enumerate(group):
            step = 0 if k == len(group) - 1 else 16
            aux += struct.pack("<IHHII", 0, 0, 2 + k, offsets[name], step)
        last = n == len(groups) - 1
        verneed += (
            struct.pack(
                "<HHIII",
                1,
                len(group),
                offsets["libc.so.6"],
                16,
                0 if last else 16 + len(aux),
            )
            + aux
        )
    shstr = b"\0.gnu.version_r\0.dynstr\0"
    body = verneed + strings + shstr
    base = 64
    shoff = base + len(body)
    # Null, `.gnu.version_r` (linked to `.dynstr`), `.dynstr` and the section name table.
    headers = bytes(64)
    headers += struct.pack(
        "<IIQQQQIIQQ", 1, 0x6FFFFFFE, 2, 0, base, len(verneed), 2, 1, 8, 16
    )
    headers += struct.pack(
        "<IIQQQQIIQQ", 16, 3, 0, 0, base + len(verneed), len(strings), 0, 0, 1, 0
    )
    headers += struct.pack(
        "<IIQQQQIIQQ",
        0,
        3,
        0,
        0,
        base + len(verneed) + len(strings),
        len(shstr),
        0,
        0,
        1,
        0,
    )
    header = b"\x7fELF\x02\x01\x01" + bytes(9)
    header += struct.pack(
        "<HHIQQQIHHHHHH", 3, 62, 1, 0, 0, shoff, 0, 64, 0, 0, 64, 4, 3
    )
    return header + body + headers


def _make_built(
    tmp_path: Path,
    *,
    host_bytes: bytes = elf_needing("GLIBC_2.2.5", "GLIBC_2.31"),
    lib_bytes: bytes = elf_needing("GLIBC_2.17"),
    launcher_bytes: bytes = elf_needing("GLIBC_2.31"),
    include_optional: bool = False,
) -> tuple[Path, bytes]:
    built = tmp_path / "built"
    built.mkdir(exist_ok=True)
    host = built / release_build.host_name("linux")
    lib = built / release_build.library_name("linux")
    launcher = built / pack_linux.LAUNCHER_NAME
    cards = built / "data" / "card-store.tsv"
    audio_file = built / "data" / "audio" / "a.m4a"
    cards.parent.mkdir(parents=True, exist_ok=True)
    audio_file.parent.mkdir(parents=True, exist_ok=True)
    host.write_bytes(host_bytes)
    lib.write_bytes(lib_bytes)
    launcher.write_bytes(launcher_bytes)
    (built / release_build.LINUX_COPYRIGHT).write_bytes(NOTICES)
    cards.write_bytes(b"cards-data")
    audio_file.write_bytes(b"audio-data")

    entries = [
        FileEntry(
            release_build.library_name("linux"),
            hashlib.sha256(lib_bytes).hexdigest(),
            len(lib_bytes),
        ),
        FileEntry(
            "data/audio/a.m4a",
            hashlib.sha256(b"audio-data").hexdigest(),
            len(b"audio-data"),
        ),
        FileEntry(
            "data/card-store.tsv",
            hashlib.sha256(b"cards-data").hexdigest(),
            len(b"cards-data"),
        ),
    ]
    if include_optional:
        opt = built / "data" / "cards-ja.bin"
        opt.write_bytes(b"ja-cards")
        entries.append(
            FileEntry(
                "data/cards-ja.bin",
                hashlib.sha256(b"ja-cards").hexdigest(),
                len(b"ja-cards"),
                group="cards-ja",
            )
        )

    m = manifest.build(
        serial=7,
        sha=COMMIT,
        built_at="2026-12-06T12:00:00Z",
        platform="linux-x64",
        interface=(3, 1),
        save_format=16,
        files=entries,
        bad=[],
    )
    return built, manifest.to_bytes(m)


def test_pack_linux_layout_and_determinism(tmp_path: Path) -> None:
    built, manifest_bytes = _make_built(tmp_path, include_optional=True)

    pkg1 = pack_linux.pack(
        COMMIT, built, manifest_bytes, SIGNATURE, out_dir=tmp_path / "out1"
    )
    pkg2 = pack_linux.pack(
        COMMIT, built, manifest_bytes, SIGNATURE, out_dir=tmp_path / "out2"
    )

    assert pkg1.installer.name == f"vellum-{COMMIT}-linux-x64.tar.gz"
    assert pkg1.installer.read_bytes() == pkg2.installer.read_bytes()

    expected_files = (
        "vellum/host-version.json",
        "vellum/vellum_desktop",
    )
    assert pkg1.files == expected_files

    with tarfile.open(pkg1.installer, "r:gz") as tar:
        members = {m.name: m for m in tar.getmembers() if m.isfile()}
        assert tuple(sorted(members)) == expected_files
        assert members["vellum/vellum_desktop"].mode & 0o777 == 0o755
        assert members["vellum/host-version.json"].mode & 0o777 == 0o644
        assert json.loads(tar.extractfile("vellum/host-version.json").read()) == {  # type: ignore[union-attr]
            "commit": COMMIT,
            "serial": 7,
        }


def test_pack_linux_rejects_bad_inputs(tmp_path: Path) -> None:
    built, manifest_bytes = _make_built(tmp_path)

    with pytest.raises(pack_linux.PackError):
        pack_linux.pack("not-a-sha", built, manifest_bytes, SIGNATURE)

    with pytest.raises(pack_linux.PackError):
        pack_linux.pack("c" * 40, built, manifest_bytes, SIGNATURE)

    (built / release_build.library_name("linux")).unlink()
    with pytest.raises(pack_linux.PackError):
        pack_linux.pack(COMMIT, built, manifest_bytes, SIGNATURE)


def test_validate_archive_rejects_non_executable_host(tmp_path: Path) -> None:
    archive = tmp_path / "bad.tar.gz"
    with tarfile.open(archive, "w:gz") as tar:
        pack_linux._add_dir(tar, "vellum")
        pack_linux._add_bytes(tar, "vellum/vellum_desktop", b"host", 0o644)
    with pytest.raises(pack_linux.PackError, match="not executable"):
        pack_linux.validate_archive(archive, {"vellum/vellum_desktop"})


def test_elf_reader_finds_the_highest_glibc_version_across_libraries() -> None:
    data = elf_needing("GLIBC_2.2.5", "GLIBC_2.34", "GLIBC_2.31", "GLIBC_2.9", libs=2)
    assert pack_linux.max_glibc_version(data) == (2, 34)
    assert pack_linux.max_glibc_version(elf_needing("GLIBC_2.2.5")) == (2, 2, 5)


def test_elf_reader_ignores_other_version_names_and_rejects_non_elf() -> None:
    assert pack_linux.max_glibc_version(elf_needing("GCC_3.0")) is None
    with pytest.raises(pack_linux.PackError, match="not an ELF"):
        pack_linux.max_glibc_version(b"host-binary")
    with pytest.raises(pack_linux.PackError, match="malformed"):
        pack_linux.max_glibc_version(elf_needing("GLIBC_2.31")[:-100])


@pytest.mark.parametrize("which", ["host", "library"])
def test_pack_linux_refuses_a_binary_needing_glibc_2_34(
    tmp_path: Path, which: str
) -> None:
    new = elf_needing("GLIBC_2.34")
    built, manifest_bytes = _make_built(
        tmp_path,
        host_bytes=new if which == "host" else elf_needing("GLIBC_2.31"),
        lib_bytes=new if which == "library" else elf_needing("GLIBC_2.31"),
    )
    with pytest.raises(pack_linux.PackError, match=r"GLIBC_2\.34.*GLIBC_2\.31"):
        pack_linux.pack(COMMIT, built, manifest_bytes, SIGNATURE)


def test_pack_linux_accepts_a_binary_needing_glibc_2_31(tmp_path: Path) -> None:
    built, manifest_bytes = _make_built(
        tmp_path,
        host_bytes=elf_needing("GLIBC_2.31"),
        lib_bytes=elf_needing("GLIBC_2.31"),
    )
    assert pack_linux.pack(COMMIT, built, manifest_bytes, SIGNATURE).installer.is_file()


def test_pack_deb_determinism_layout_and_metadata(tmp_path: Path) -> None:
    launcher = elf_needing("GLIBC_2.2.5", "GLIBC_2.31")
    built, manifest_bytes = _make_built(tmp_path, launcher_bytes=launcher)

    pkg1 = pack_linux.pack_deb(COMMIT, built, manifest_bytes, out_dir=tmp_path / "deb1")
    pkg2 = pack_linux.pack_deb(COMMIT, built, manifest_bytes, out_dir=tmp_path / "deb2")

    assert pkg1.installer.name == f"vellum-{COMMIT}-linux-x64.deb"
    raw1 = pkg1.installer.read_bytes()
    raw2 = pkg2.installer.read_bytes()
    assert hashlib.sha256(raw1).hexdigest() == hashlib.sha256(raw2).hexdigest()
    assert pkg1.files == (
        "./usr/bin/vellum",
        "./usr/share/applications/vellum.desktop",
        "./usr/share/doc/vellum/copyright",
        "./usr/share/icons/hicolor/256x256/apps/vellum.png",
    )

    # Verify raw ar framing and 2-byte alignment.
    assert raw1.startswith(b"!<arch>\n")
    members = pack_linux._ar_unpack(raw1)
    assert [name for name, _ in members] == [
        "debian-binary",
        "control.tar.gz",
        "data.tar.gz",
    ]
    assert members[0][1] == b"2.0\n"

    # Verify control and md5sums.
    with tarfile.open(fileobj=io.BytesIO(members[1][1]), mode="r:gz") as ctar:
        cfiles = {m.name: ctar.extractfile(m).read() for m in ctar.getmembers() if m.isfile()}  # type: ignore[union-attr]
    assert set(cfiles) == {"./control", "./md5sums"}

    control_text = cfiles["./control"].decode("utf-8")
    fields = dict(line.split(": ", 1) for line in control_text.splitlines())
    assert fields["Package"] == "vellum"
    assert fields["Version"] == f"0.1.7+{COMMIT[:12]}"
    assert fields["Section"] == "games"
    assert fields["Priority"] == "optional"
    assert fields["Architecture"] == "amd64"
    assert fields["Maintainer"] == "Vellum <releases@playvellum.com>"
    assert fields["Depends"] == pack_linux.DEB_DEPENDS
    assert "zenity | kdialog" in fields["Depends"]
    assert int(fields["Installed-Size"]) >= 1
    assert fields["Homepage"] == "https://playvellum.com"
    assert "Vellum" in fields["Description"]

    # Verify data.tar.gz permissions, contents, and md5sums accuracy.
    with tarfile.open(fileobj=io.BytesIO(members[2][1]), mode="r:gz") as dtar:
        dmembers = {m.name: m for m in dtar.getmembers() if m.isfile()}
        dbytes = {name: dtar.extractfile(m).read() for name, m in dmembers.items()}  # type: ignore[union-attr]

    assert dmembers["./usr/bin/vellum"].mode & 0o777 == 0o755
    assert dmembers["./usr/share/applications/vellum.desktop"].mode & 0o777 == 0o644
    assert (
        dmembers["./usr/share/icons/hicolor/256x256/apps/vellum.png"].mode & 0o777
        == 0o644
    )
    assert dmembers["./usr/share/doc/vellum/copyright"].mode & 0o777 == 0o644
    assert dbytes["./usr/share/doc/vellum/copyright"] == NOTICES
    assert dbytes["./usr/bin/vellum"] == launcher
    assert (
        b"Exec=/usr/bin/vellum %u" in dbytes["./usr/share/applications/vellum.desktop"]
    )
    assert dbytes["./usr/share/icons/hicolor/256x256/apps/vellum.png"].startswith(
        b"\x89PNG\r\n\x1a\n"
    )

    expected_md5sums = "".join(
        f"{hashlib.md5(dbytes[name]).hexdigest()}  {name.removeprefix('./')}\n"
        for name in sorted(dbytes)
    ).encode("utf-8")
    assert cfiles["./md5sums"] == expected_md5sums

    pack_linux.validate_deb(pkg1.installer)


def test_pack_deb_refuses_glibc_above_2_31(tmp_path: Path) -> None:
    built, manifest_bytes = _make_built(
        tmp_path, launcher_bytes=elf_needing("GLIBC_2.34")
    )
    with pytest.raises(pack_linux.PackError, match=r"GLIBC_2\.34.*GLIBC_2\.31"):
        pack_linux.pack_deb(COMMIT, built, manifest_bytes)


def test_pack_deb_refuses_a_build_without_license_notices(tmp_path: Path) -> None:
    built, manifest_bytes = _make_built(tmp_path)
    (built / release_build.LINUX_COPYRIGHT).unlink()
    with pytest.raises(pack_linux.PackError, match="license notices"):
        pack_linux.pack_deb(COMMIT, built, manifest_bytes)


def test_validate_deb_rejects_corrupt_or_invalid_packages(tmp_path: Path) -> None:
    built, manifest_bytes = _make_built(tmp_path)
    pkg = pack_linux.pack_deb(COMMIT, built, manifest_bytes, out_dir=tmp_path / "deb")
    valid_raw = pkg.installer.read_bytes()

    # Corrupt ar magic.
    bad_magic = tmp_path / "bad_magic.deb"
    bad_magic.write_bytes(b"not-an-ar" + valid_raw[9:])
    with pytest.raises(pack_linux.PackError, match="missing ar magic"):
        pack_linux.validate_deb(bad_magic)

    # Truncated ar archive.
    truncated = tmp_path / "truncated.deb"
    truncated.write_bytes(valid_raw[:-10])
    with pytest.raises(pack_linux.PackError, match="truncated"):
        pack_linux.validate_deb(truncated)

    # Wrong ar member order.
    members = pack_linux._ar_unpack(valid_raw)
    reordered = tmp_path / "reordered.deb"
    reordered.write_bytes(pack_linux._ar_pack([members[0], members[2], members[1]]))
    with pytest.raises(pack_linux.PackError, match="member order"):
        pack_linux.validate_deb(reordered)

    # Tampered md5sums.
    control_tar = pack_linux._tar_gz_bytes(
        [
            (
                "./control",
                pack_linux._read_deb_tar(members[1][1], "control.tar.gz")["./control"][
                    0
                ],
                0o644,
            ),
            ("./md5sums", b"0" * 32 + b"  usr/bin/vellum\n", 0o644),
        ]
    )
    bad_md5 = tmp_path / "bad_md5.deb"
    bad_md5.write_bytes(
        pack_linux._ar_pack([members[0], ("control.tar.gz", control_tar), members[2]])
    )
    with pytest.raises(pack_linux.PackError, match="md5sums mismatch"):
        pack_linux.validate_deb(bad_md5)

    # Launcher needing GLIBC > 2.31 inside an otherwise well-formed .deb.
    data_files = pack_linux._read_deb_tar(members[2][1], "data.tar.gz")
    bad_launcher = elf_needing("GLIBC_2.34")
    bad_data_entries = sorted(
        [
            (
                name,
                bad_launcher if name == pack_linux.DEB_BIN_PATH else content,
                mode,
            )
            for name, (content, mode) in data_files.items()
        ],
        key=lambda item: item[0],
    )
    bad_glibc_deb = tmp_path / "bad_glibc.deb"
    bad_glibc_deb.write_bytes(
        pack_linux._ar_pack(
            [
                members[0],
                members[1],
                ("data.tar.gz", pack_linux._tar_gz_bytes(bad_data_entries)),
            ]
        )
    )
    with pytest.raises(pack_linux.PackError, match=r"GLIBC_2\.34.*GLIBC_2\.31"):
        pack_linux.validate_deb(bad_glibc_deb)
