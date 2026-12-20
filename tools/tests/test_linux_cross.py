"""The cached Linux sysroot is usable without dpkg or the host's development libraries."""

from __future__ import annotations

import argparse
import hashlib
import io
import os
import shutil
import subprocess
import tarfile
from pathlib import Path

import pytest

from vellum_tools import linux_cross


def ar_member(name: str, body: bytes) -> bytes:
    header = f"{name + '/':16}{0:<12}{0:<6}{0:<6}{'100644':8}{len(body):<10}`\n"
    return header.encode("ascii") + body + b"\n" * (len(body) % 2)


def deb_archive(
    files: dict[str, bytes],
    links: tuple[tuple[str, str], ...] = (),
    *,
    compression: str,
) -> bytes:
    payload = io.BytesIO()
    with tarfile.open(fileobj=payload, mode=f"w:{compression}") as archive:
        for name, body in files.items():
            entry = tarfile.TarInfo(name)
            entry.size = len(body)
            archive.addfile(entry, io.BytesIO(body))
        for name, target in links:
            entry = tarfile.TarInfo(name)
            entry.type = tarfile.SYMTYPE
            entry.linkname = target
            archive.addfile(entry)
    return (
        b"!<arch>\n"
        + ar_member("debian-binary", b"2.0\n")
        + ar_member("control.tar.gz", b"odd")
        + ar_member(f"data.tar.{compression}", payload.getvalue())
    )


@pytest.mark.parametrize("compression", ["gz", "xz", "zst"])
def test_deb_extracts_the_data_member(tmp_path: Path, compression: str) -> None:
    archive = deb_archive(
        {"./usr/include/libudev.h": b"header"}, compression=compression
    )
    linux_cross.extract_deb(io.BytesIO(archive), tmp_path)
    assert (tmp_path / "usr/include/libudev.h").read_bytes() == b"header"
    assert list(tmp_path.iterdir()) == [tmp_path / "usr"]


def test_deb_rejects_tar_paths_outside_the_sysroot(tmp_path: Path) -> None:
    archive = deb_archive({"../outside": b"outside"}, compression="gz")
    with pytest.raises(tarfile.OutsideDestinationError):
        linux_cross.extract_deb(io.BytesIO(archive), tmp_path / "sysroot")
    assert not (tmp_path / "outside").exists()


def test_zigbuild_checks_the_executables_version(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(linux_cross.shutil, "which", lambda _: "/tools/cargo-zigbuild")

    def run(command: list[str], **_options: object) -> subprocess.CompletedProcess[str]:
        assert command == ["/tools/cargo-zigbuild", "--version"]
        return subprocess.CompletedProcess[str](command, 0, "cargo-zigbuild 0.24.1\n")

    monkeypatch.setattr(linux_cross.subprocess, "run", run)
    assert linux_cross.have_zigbuild()


def pc_file(name: str, libdir: str, library: str) -> bytes:
    return (
        "prefix=/usr\n"
        f"libdir={libdir}\n"
        "includedir=${prefix}/include\n"
        f"Name: {name}\nDescription: Test library\nVersion: 1\n"
        f"Libs: -L${{libdir}} -l{library}\nCflags: -I${{includedir}}\n"
    ).encode()


@pytest.fixture
def setup_tools(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    monkeypatch.setattr(linux_cross, "have_target", lambda: True)
    monkeypatch.setattr(linux_cross, "have_zigbuild", lambda: True)
    monkeypatch.setattr(linux_cross, "zig_bin", lambda: Path())
    monkeypatch.setattr(linux_cross.shutil, "which", lambda _: "/tools/pkg-config")
    return tmp_path / "linux-sysroot"


def test_setup_verifies_the_package_before_extracting(
    setup_tools: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    monkeypatch.setattr(linux_cross, "SYSROOT_PACKAGES", (("fake.deb", "0" * 64),))
    monkeypatch.setattr(
        linux_cross.urllib.request,
        "urlretrieve",
        lambda _url, file: file.write_bytes(b"bad"),
    )
    assert linux_cross.setup(argparse.Namespace()) == 1
    assert "fake.deb has SHA-256" in capsys.readouterr().err
    assert not setup_tools.exists()


def test_setup_keeps_library_symlinks_and_reuses_the_verified_sysroot(
    setup_tools: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    if os.name == "nt":
        pytest.skip("Linux sysroot setup uses Unix symlinks")
    pc = "usr/lib/x86_64-linux-gnu/pkgconfig"
    archive: bytes = deb_archive(
        {
            f"{pc}/alsa.pc": pc_file(
                "alsa", "${prefix}/lib/x86_64-linux-gnu", "asound"
            ),
            f"{pc}/libudev.pc": pc_file("libudev", "/lib/x86_64-linux-gnu", "udev"),
            "lib/x86_64-linux-gnu/libudev.so.1": b"udev",
            "usr/lib/x86_64-linux-gnu/libasound.so.2": b"alsa",
            "usr/include/libudev.h": b"udev header",
            "usr/include/alsa/asoundlib.h": b"alsa header",
        },
        (
            ("lib/x86_64-linux-gnu/libudev.so", "libudev.so.1"),
            ("usr/lib/x86_64-linux-gnu/libasound.so", "libasound.so.2"),
        ),
        compression="xz",
    )
    digest = hashlib.sha256(archive).hexdigest()
    monkeypatch.setattr(linux_cross, "SYSROOT_PACKAGES", (("fake.deb", digest),))
    requests: list[str] = []

    def download(url: str, file: Path) -> None:
        requests.append(url)
        file.write_bytes(archive)

    monkeypatch.setattr(linux_cross.urllib.request, "urlretrieve", download)
    assert "missing the focal Linux sysroot" in (linux_cross.missing() or "")
    assert "just linux-setup" in (linux_cross.missing() or "")
    assert linux_cross.setup(argparse.Namespace()) == 0
    assert linux_cross.setup(argparse.Namespace()) == 0
    assert requests == [f"{linux_cross.UBUNTU_POOL}/fake.deb"]
    assert linux_cross.missing() is None
    assert (setup_tools / "lib/x86_64-linux-gnu/libudev.so").read_bytes() == b"udev"
    assert (
        setup_tools / "usr/lib/x86_64-linux-gnu/libasound.so"
    ).read_bytes() == b"alsa"
    (setup_tools / "lib/x86_64-linux-gnu/libudev.so.1").unlink()
    assert "missing the focal Linux sysroot" in (linux_cross.missing() or "")


def test_environment_selects_the_sysroot_and_zig(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    zig = tmp_path / "zig"
    monkeypatch.setattr(linux_cross, "zig_bin", lambda: zig)
    base = {"PATH": "host-bin", "PKG_CONFIG_PATH": "host-pc", "PROFILE": "release"}
    root = tmp_path / "linux-sysroot"
    pc = str(root / "usr/lib/x86_64-linux-gnu/pkgconfig")
    assert linux_cross.environment(base) == {
        "PATH": f"{zig}{os.pathsep}host-bin",
        "PROFILE": "release",
        "PKG_CONFIG_ALLOW_CROSS": "1",
        "PKG_CONFIG_SYSROOT_DIR": str(root),
        "PKG_CONFIG_PATH": pc,
        "PKG_CONFIG_LIBDIR": pc,
    }
    assert base["PKG_CONFIG_PATH"] == "host-pc"
    monkeypatch.setattr(linux_cross, "zig_bin", lambda: Path())
    assert linux_cross.environment(base)["PATH"] == "host-bin"


def test_pkg_config_resolves_linux_library_paths(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    if os.name == "nt" or shutil.which("pkg-config") is None:
        pytest.skip("Linux sysroot setup requires a Unix host with pkg-config")
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    root = tmp_path / "linux-sysroot"
    pc = root / "usr/lib/x86_64-linux-gnu/pkgconfig"
    pc.mkdir(parents=True)
    (pc / "alsa.pc").write_bytes(
        pc_file("alsa", "${prefix}/lib/x86_64-linux-gnu", "asound")
    )
    (pc / "libudev.pc").write_bytes(pc_file("libudev", "/lib/x86_64-linux-gnu", "udev"))
    env = linux_cross.environment()
    flags = subprocess.check_output(
        ["pkg-config", "--cflags", "--libs", "alsa", "libudev"], env=env, text=True
    )
    assert f"-I{root / 'usr/include'}" in flags
    assert f"-L{root / 'usr/lib/x86_64-linux-gnu'}" in flags
    assert f"-L{root / 'lib/x86_64-linux-gnu'}" in flags
    assert "-lasound" in flags.split()
    assert "-ludev" in flags.split()
