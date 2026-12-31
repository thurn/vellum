"""`tools/cloud/setup_codex.sh` on a fixture of an unprivileged Debian container.

The fixture puts stand-ins for the image's commands (`apt-get`, `dpkg-query`, `dpkg-deb`,
`pkg-config`, `cc`) first on `PATH`, serves the downloads from a local folder through
`CODEX_MIRROR`, and builds a one-commit Git repository whose `ignite/` is a stand-in that the
fake `cargo` "builds". The script itself is the real one.
"""

import hashlib
import io
import json
import os
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tomllib
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from threading import Thread

import pytest

from vellum_tools import bench

SCRIPT: Path = Path(__file__).resolve().parents[1] / "cloud" / "setup_codex.sh"
ALSA_VERSION: str = "1.2.11-1"
UDEV_VERSION: str = "255.4-1ubuntu8.19"

RUNS_AS_ROOT: bool = hasattr(os, "geteuid") and os.geteuid() == 0

pytestmark: list[pytest.MarkDecorator] = [
    pytest.mark.skipif(sys.platform == "win32", reason="the setup runs on Linux"),
    pytest.mark.usefixtures("isolated_git"),
]


def executable(path: Path, text: str) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
    path.chmod(path.stat().st_mode | stat.S_IXUSR)
    return path


def tarball(path: Path, members: dict[str, bytes]) -> None:
    with tarfile.open(path, "w:gz") as archive:
        for name, data in members.items():
            info = tarfile.TarInfo(name)
            info.size = len(data)
            info.mode = 0o755
            archive.addfile(info, io.BytesIO(data))


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


# The fake `cargo` handles `fetch` and writes the executable that the script stores as the release `ignite`.
FAKE_CARGO = """#!/bin/sh
if [ "$1" = fetch ]; then
  [ -z "$FAKE_CARGO_FETCH_CWD" ] || pwd > "$FAKE_CARGO_FETCH_CWD"
  case " $* " in
    *" --locked "*) ;;
    *) exit 2 ;;
  esac
  case " $* " in
    *" --offline "*)
      [ -z "$FAKE_CARGO_FETCH_LOG" ] || echo offline >> "$FAKE_CARGO_FETCH_LOG"
      [ -f "$CARGO_HOME/registry/index/fixture" ] &&
        cmp -s Cargo.lock "$CARGO_HOME/registry/cache/fixture.lock"
      exit $?
      ;;
  esac
  [ -z "$FAKE_CARGO_FETCH_LOG" ] || echo online >> "$FAKE_CARGO_FETCH_LOG"
  if [ -n "$FAKE_CARGO_FETCH_ERROR" ]; then
    echo "$FAKE_CARGO_FETCH_ERROR" >&2
    exit 1
  fi
  mkdir -p "$CARGO_HOME/registry/index" "$CARGO_HOME/registry/cache"
  touch "$CARGO_HOME/registry/index/fixture"
  cp Cargo.lock "$CARGO_HOME/registry/cache/fixture.lock"
  exit 0
fi
if [ -n "$FAKE_IGNITE_BUILD_LOG" ]; then
  {
    printf '%s\\n' "$*"
    cat ignite/Cargo.toml ignite/Cargo.lock rust-toolchain.toml .cargo/config.toml
  } >> "$FAKE_IGNITE_BUILD_LOG"
fi
dir=
while [ $# -gt 0 ]; do
  [ "$1" = --target-dir ] && dir=$2
  shift
done
mkdir -p "$dir/release"
printf '#!/bin/sh\\necho ignite\\n' > "$dir/release/ignite"
chmod +x "$dir/release/ignite"
"""

# The fake `rustup-init` installs the pinned compiler, proxies and requested targets.
FAKE_RUSTUP_INIT = f"""#!/bin/sh
args=$*
arch=$(uname -m)
[ "$arch" != arm64 ] || arch=aarch64
channel=1.98.1
toolchain="$RUSTUP_HOME/toolchains/$channel-$arch-unknown-linux-gnu"
mkdir -p "$CARGO_HOME/bin" "$toolchain/bin"
for tool in cargo rustc rustdoc rustfmt cargo-fmt clippy-driver cargo-clippy rustup; do
  printf '#!/bin/sh\\necho rustc %s fixture\\n' "$channel" > "$toolchain/bin/$tool"
  chmod +x "$toolchain/bin/$tool"
  cp "$toolchain/bin/$tool" "$CARGO_HOME/bin/$tool"
done
cat > "$CARGO_HOME/bin/cargo" <<'EOF'
{FAKE_CARGO}EOF
while [ "$#" -gt 1 ]; do
  if [ "$1" = -t ]; then
    mkdir -p "$toolchain/lib/rustlib/$2"
    shift
  fi
  shift
done
echo "$args" > "$RUSTUP_HOME/args"
"""

# A `pkg-config` that looks in `PKG_CONFIG_PATH`, then in the fixture's own system folder, the
# way the real one searches its path and then its built-in folders.
FAKE_PKG_CONFIG = """#!/bin/sh
shift_exists=
while [ $# -gt 0 ]; do
  case "$1" in
    --exists | --variable=*) mode=$1 ;;
    *) name=$1 ;;
  esac
  shift
done
IFS=:
for dir in $PKG_CONFIG_PATH $FAKE_SYSTEM_PKGCONFIG; do
  if [ -f "$dir/$name.pc" ]; then
    case "$mode" in
      --variable=*) sed -n "s/^${mode#--variable=}=//p" "$dir/$name.pc" ;;
    esac
    exit 0
  fi
done
exit 1
"""

FAKE_APT_GET = f"""#!/bin/sh
lists=
while [ "$1" = -o ]; do
  case "$2" in Dir::State::lists=*) lists=${{2#*=}} ;; esac
  shift 2
done
if [ "$1" = update ]; then
  [ -d "$lists/partial" ] && [ -d "$TMPDIR" ] || exit 2
  touch "$lists/fixture-packages"
  exit 0
fi
[ "$1" = download ] || exit 2
if [ -n "$FAKE_APT_NO_INDEX" ] && [ ! -f "$lists/fixture-packages" ]; then
  echo 'E: Unable to locate package libasound2-dev' >&2
  exit 100
fi
case "$2" in
  libasound2-dev={ALSA_VERSION}) cp "$FAKE_DEB_SOURCE" libasound2-dev_{ALSA_VERSION}_amd64.deb ;;
  libudev-dev:amd64={UDEV_VERSION})
    if [ -n "$FAKE_NO_UDEV_DEV" ]; then
      echo "E: no such version $2" >&2
      exit 100
    fi
    cp "$FAKE_UDEV_DEB_SOURCE" libudev-dev_{UDEV_VERSION}_amd64.deb ;;
  zstd) cp "$FAKE_ZSTD_DEB_SOURCE" zstd_1.5.5_amd64.deb ;;
  valgrind) cp "$FAKE_VALGRIND_DEB_SOURCE" valgrind_1:3.24.0-3_amd64.deb ;;
  *) echo "E: no such version $2" >&2; exit 100 ;;
esac
"""

FAKE_DPKG_QUERY = f"""#!/bin/sh
case "$*" in
  *libasound2t64*) [ -n "$FAKE_NO_ALSA_RUNTIME" ] && exit 1; printf '%s' {ALSA_VERSION} ;;
  '-L libudev1:amd64') printf '%s\\n' "$FAKE_UDEV_RUNTIME" ;;
  '-W -f=${{Version}} libudev1:amd64') printf '%s' {UDEV_VERSION} ;;
  *) exit 1 ;;
esac
"""

# `dpkg-deb -x <deb> <dir>` and `dpkg-deb -f <deb> Version`: the fixture's ".deb" is a plain tar archive.
FAKE_DPKG_DEB = """#!/bin/sh
if [ "$1" = -f ]; then
  printf '%s\\n' "${FAKE_VALGRIND_VERSION:-1:3.24.0-3}"
  exit 0
fi
tar -xf "$2" -C "$3"
"""

ALSA_PC = """prefix=/usr
exec_prefix=${prefix}
libdir=/usr/lib/x86_64-linux-gnu
includedir=/usr/include
Name: alsa
Description: Advanced Linux Sound Architecture (ALSA) - Library
Version: 1.2.11
"""

UDEV_PC = """prefix=/usr
exec_prefix=/usr
libdir=/usr/lib/x86_64-linux-gnu
includedir=/usr/include
Name: libudev
Description: Library to access udev device information
Version: 255
Libs: -L${libdir} -ludev
Cflags: -I${includedir}
"""


class Fixture:
    def __init__(self, root: Path) -> None:
        self.root: Path = root
        self.shims: Path = root / "shims"
        self.mirror: Path = root / "mirror"
        self.system_pc: Path = root / "system-pc"
        self.home: Path = root / "home"
        self.repo: Path = root / "repo"
        self.home.mkdir()
        self.mirror.mkdir()
        self.system_pc.mkdir()
        (self.system_pc / "openssl.pc").write_text("prefix=/usr/system-openssl\n")
        self.make_commands()
        self.make_downloads()
        self.make_repo()

    def make_commands(self) -> None:
        # The system commands the script needs, by symlink, so that a fixture can omit one.
        for name in (
            "curl",
            "tar",
            "git",
            "sha256sum",
            "awk",
            "sed",
            "gzip",
            "dirname",
            "basename",
            "mktemp",
            "head",
            "tail",
            "ls",
            "rm",
            "rmdir",
            "mv",
            "cp",
            "mkdir",
            "touch",
            "chmod",
            "ln",
            "readlink",
            "cmp",
            "cat",
            "uname",
            "sh",
            "sleep",
            "bash",
            "env",
            "date",
            "id",
            "wc",
            "tr",
            "cut",
            "sort",
            "grep",
        ):
            # The standard system folders come first: a container can put a wrapper
            # (such as an rm guard) first on PATH that only works with the full PATH.
            found = (
                shutil.which(name, path="/bin:/usr/bin")
                or shutil.which(name, path="/sbin:/usr/sbin")
                or shutil.which(name)
            )
            if found:
                self.shims.mkdir(parents=True, exist_ok=True)
                (self.shims / name).symlink_to(found)
        executable(self.shims / "python3", f'#!/bin/sh\nexec "{sys.executable}" "$@"\n')
        executable(self.shims / "cc", "#!/bin/sh\n")
        executable(self.shims / "pkg-config", FAKE_PKG_CONFIG)
        executable(self.shims / "apt-get", FAKE_APT_GET)
        executable(
            self.shims / "dpkg",
            '#!/bin/sh\n[ "$1" = --print-architecture ] && echo amd64\n',
        )
        executable(self.shims / "dpkg-query", FAKE_DPKG_QUERY)
        executable(self.shims / "dpkg-deb", FAKE_DPKG_DEB)

    def make_downloads(self) -> None:
        deb = self.root / "libasound2-dev.deb"
        with tarfile.open(deb, "w") as archive:
            for name, data in {
                "usr/include/alsa/asoundlib.h": b"/* alsa */\n",
                "usr/lib/x86_64-linux-gnu/pkgconfig/alsa.pc": ALSA_PC.encode(),
            }.items():
                info = tarfile.TarInfo(name)
                info.size = len(data)
                archive.addfile(info, io.BytesIO(data))
            link = tarfile.TarInfo("usr/lib/x86_64-linux-gnu/libasound.so")
            link.type = tarfile.SYMTYPE
            link.linkname = "libasound.so.2.0.0"
            archive.addfile(link)
        self.deb: Path = deb
        self.udev_runtime: Path = self.root / "image/lib/x86_64-linux-gnu/libudev.so.1"
        self.udev_runtime.parent.mkdir(parents=True)
        self.udev_runtime.touch()
        self.udev_deb: Path = self.root / "libudev-dev.deb"
        with tarfile.open(self.udev_deb, "w") as archive:
            for name, data in {
                "usr/include/libudev.h": b"int fixture_udev_version(void);\n",
                "usr/lib/x86_64-linux-gnu/pkgconfig/libudev.pc": UDEV_PC.encode(),
            }.items():
                info = tarfile.TarInfo(name)
                info.size = len(data)
                archive.addfile(info, io.BytesIO(data))
            link = tarfile.TarInfo("usr/lib/x86_64-linux-gnu/libudev.so")
            link.type = tarfile.SYMTYPE
            link.linkname = "libudev.so.1"
            archive.addfile(link)
        zstd_deb = self.root / "zstd.deb"
        with tarfile.open(zstd_deb, "w") as archive:
            data = b'#!/bin/sh\nexec gzip -d "$@"\n'
            info = tarfile.TarInfo("usr/bin/zstd")
            info.size = len(data)
            info.mode = 0o755
            archive.addfile(info, io.BytesIO(data))
        self.zstd_deb: Path = zstd_deb
        valgrind_deb = self.root / "valgrind.deb"
        with tarfile.open(valgrind_deb, "w") as archive:
            for name, data in {
                "usr/bin/valgrind": b'#!/bin/sh\necho "valgrind-3.24.0:$VALGRIND_LIB"\n',
                "usr/libexec/valgrind/callgrind-amd64-linux": b"",
            }.items():
                info = tarfile.TarInfo(name)
                info.size = len(data)
                info.mode = 0o755
                archive.addfile(info, io.BytesIO(data))
        self.valgrind_deb: Path = valgrind_deb
        arch = "aarch64" if self.arm() else "x86_64"
        # Each file has the last part of the URL the script would download it from.
        rustup = executable(self.mirror / "rustup-init", FAKE_RUSTUP_INIT)
        just = self.mirror / f"just-1.59.0-{arch}-unknown-linux-musl.tar.gz"
        tarball(just, {"just": b"#!/bin/sh\necho just\n"})
        nextest = self.mirror / f"cargo-nextest-0.9.149-{arch}-unknown-linux-gnu.tar.gz"
        tarball(nextest, {"cargo-nextest": b"#!/bin/sh\necho nextest\n"})
        uv = self.mirror / f"uv-{arch}-unknown-linux-gnu.tar.gz"
        tarball(uv, {f"uv-{arch}-unknown-linux-gnu/uv": b"#!/bin/sh\n"})
        self.checksums: Path = self.root / "checksums"
        self.checksums.write_text(
            f"rustup-{arch} {sha(rustup)}\njust-{arch} {sha(just)}\nuv-{arch} {sha(uv)}\n"
            f"nextest-{arch} {sha(nextest)}\n"
        )

    @staticmethod
    def arm() -> bool:
        return os.uname().machine in ("aarch64", "arm64")

    def git(self, *args: str) -> str:
        return subprocess.run(
            [
                "git",
                "-C",
                str(self.repo),
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                *args,
            ],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()

    def make_repo(self) -> None:
        (self.repo / "ignite").mkdir(parents=True)
        modules = Path("tools/src/vellum_tools")
        (self.repo / modules).mkdir(parents=True)
        for name in (
            "__init__",
            "additions_merge",
            "bug_history_merge",
            "capability_merge",
            "efficiency_merge",
            "merge_drivers",
            "oracle_lists",
            "python_additions_merge",
        ):
            path = modules / f"{name}.py"
            shutil.copy2(SCRIPT.parents[2] / path, self.repo / path)
        (self.repo / "ignite/Cargo.toml").write_text("[workspace]\n")
        (self.repo / "rust-toolchain.toml").write_text(
            '[toolchain]\nchannel = "1.98.1"\ncomponents = ["rustfmt", "clippy"]\n'
        )
        (self.repo / "ignite.toml").write_text(
            '[repository]\nrelease = "refs/ignite/release"\n'
        )
        subprocess.run(
            ["git", "init", "-q", "-b", "master", str(self.repo)], check=True
        )
        self.git("add", ".")
        self.git("commit", "-q", "-m", "init")
        self.commit: str = self.git("rev-parse", "HEAD")
        # `origin` is the repository itself, with the release ref pointing at the commit.
        self.git("remote", "add", "origin", str(self.repo))
        self.git("update-ref", "refs/ignite/release", self.commit)
        self.git("fetch", "-q", "origin", "master:refs/remotes/origin/master")

    def env(self, **extra: str) -> dict[str, str]:
        env = {
            "PATH": str(self.shims),
            "HOME": str(self.home),
            "CODEX_MIRROR": self.mirror.as_uri(),
            "CODEX_CHECKSUMS": str(self.checksums),
            "FAKE_DEB_SOURCE": str(self.deb),
            "FAKE_UDEV_DEB_SOURCE": str(self.udev_deb),
            "FAKE_UDEV_RUNTIME": str(self.udev_runtime),
            "FAKE_ZSTD_DEB_SOURCE": str(self.zstd_deb),
            "FAKE_VALGRIND_DEB_SOURCE": str(self.valgrind_deb),
            "FAKE_SYSTEM_PKGCONFIG": str(self.system_pc),
            "VELLUM_CLOUD_CARGO_ALIAS": str(self.root / "cargo-alias"),
            # A JDK installed on the machine running the test must not stand in for the
            # one the script should download.
            "VELLUM_CODEX_JVM_DIR": str(self.root / "jvm"),
        }
        env.update(extra)
        return env

    def run(self, **extra: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            ["bash", str(SCRIPT), str(self.repo)],
            env=self.env(**extra),
            capture_output=True,
            text=True,
        )

    @property
    def state(self) -> Path:
        return self.home / ".vellum-codex"


@pytest.fixture
def fixture(tmp_path: Path) -> Fixture:
    return Fixture(tmp_path)


def snapshot(root: Path) -> dict[str, tuple[int, bool]]:
    return {
        str(p.relative_to(root)): (p.lstat().st_mtime_ns, p.is_symlink())
        for p in sorted(root.rglob("*"))
        if (p.is_file() or p.is_symlink()) and p.parent.name != "work"
    }


def test_fresh_setup_then_repeat(fixture: Fixture) -> None:
    first = fixture.run()
    assert first.returncode == 0, first.stderr + first.stdout
    state = fixture.state
    assert (state / "cargo/bin/cargo").is_file()
    assert "--default-toolchain 1.98.1" in (state / "rustup/args").read_text()
    assert (state / "bin/just").is_file()
    assert (state / "bin/uv").is_file()
    assert (state / "bin/cargo-nextest").is_file()
    assert (state / "bin/zstd").is_file()
    assert (state / "cargo/config.toml").is_file()
    assert 'debug = "line-tables-only"' in (state / "cargo/config.toml").read_text()
    assert (fixture.root / "cargo-alias").resolve() == (state / "cargo").resolve()
    assert (state / "session").stat().st_mode & 0o777 == 0o700
    stored = state / "ignite/bin" / fixture.commit / "ignite"
    assert stored.is_file() and os.access(stored, os.X_OK)
    assert (state / "bin/ignite").resolve() == stored.resolve()
    assert not (state / "ignite-target").exists()

    # The session environment holds the writable tool and cache paths and `ignite` on PATH.
    probe = subprocess.run(
        [
            "bash",
            "-c",
            f'. {state}/env.sh; printf \'%s\\n\' "$CARGO_HOME" "$RUSTUP_HOME" '
            '"$IGNITE_HOME" "$IGNITE_CLOUD_DIR" "$VELLUM_CACHE" "$UV_CACHE_DIR" "$UV_TOOL_DIR" "$TMPDIR"; '
            "printf '%s\\n' \"$CARGO_PROFILE_TEST_DEBUG\"; command -v ignite",
        ],
        env=fixture.env(),
        capture_output=True,
        text=True,
        check=True,
    ).stdout.split()
    *folders, debug, ignite = probe
    assert debug == "line-tables-only"
    assert str(state / "session") in folders
    assert str(state / "tmp") in folders
    assert ignite == str(state / "bin/ignite")
    for folder in folders:
        assert Path(folder).is_dir() and os.access(folder, os.W_OK), folder

    # pkg-config resolves the staged ALSA package, and a system package is still found.
    env = fixture.env(PKG_CONFIG_PATH="")
    resolve = subprocess.run(
        [
            "bash",
            "-c",
            f". {state}/env.sh; pkg-config --variable=prefix alsa; "
            "pkg-config --variable=prefix openssl",
        ],
        env=env,
        capture_output=True,
        text=True,
        check=True,
    ).stdout.split()
    assert resolve == [f"{state}/alsa/usr", "/usr/system-openssl"]
    link = state / "alsa/usr/lib/x86_64-linux-gnu/libasound.so"
    assert (state / "alsa/usr/include/alsa/asoundlib.h").is_file() and link.is_symlink()

    before = snapshot(state)
    second = fixture.run()
    assert second.returncode == 0, second.stderr + second.stdout
    assert snapshot(state) == before


@pytest.mark.parametrize("compatible", [True, False])
def test_worker_bootstraps_from_an_older_published_ignite(
    fixture: Fixture, compatible: bool
) -> None:
    saved = fixture.run()
    assert saved.returncode == 0, saved.stderr + saved.stdout
    fixture.git("commit", "--allow-empty", "-qm", "new release")
    release = fixture.git("rev-parse", "HEAD")
    fixture.git("update-ref", "refs/ignite/release", release)

    # The fixture's synthetic commit stands in for a published build that
    # contains the change to exchange the code before upgrading.
    git = fixture.shims / "git"
    real_git = git.resolve()
    git.unlink()
    executable(
        git,
        f'#!/bin/sh\nif [ "$3" = merge-base ] && [ "$6" = {fixture.commit} ]; then\n'
        f'  exit 0\nfi\nexec "{real_git}" "$@"\n',
    )
    installed = fixture.state / "ignite/bin" / fixture.commit / "ignite"
    if not compatible:
        executable(installed, "#!/bin/sh\nexit 1\n")
    state = fixture.root / "worker"
    prepared = fixture.run(
        VELLUM_CODEX_HOME=str(state),
        VELLUM_CODEX_IGNITE_CACHE=str(fixture.state),
        VELLUM_CODEX_SKIP_SOURCE="1",
    )
    assert prepared.returncode == 0, prepared.stderr + prepared.stdout
    selected = fixture.commit if compatible else release
    assert (
        state / "bin/ignite"
    ).resolve() == state / "ignite/bin" / selected / "ignite"
    assert fixture.git("rev-parse", "refs/remotes/origin/ignite-release") == selected


def test_nextest_reaps_timed_out_action_children(fixture: Fixture) -> None:
    if sys.platform != "linux":
        pytest.skip("Linux child subreapers")
    setup = fixture.run()
    assert setup.returncode == 0, setup.stderr + setup.stdout
    executable(
        fixture.state / "bin/cargo-nextest",
        """#!/usr/bin/env python3
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

assert sys.argv[1:] == ["nextest", "run"]
script = subprocess.Popen(
    ["sh", "-c", "sleep 30 & echo $!; wait"],
    stdout=subprocess.PIPE,
    text=True,
    start_new_session=True,
)
child = int(script.stdout.readline())
script.kill()
try:
    assert script.wait() == -signal.SIGKILL
    status = Path(f"/proc/{child}/status").read_text().splitlines()
    assert f"PPid:\t{os.getppid()}" in status, "the nextest wrapper must adopt the child"
finally:
    os.killpg(script.pid, signal.SIGKILL)
# The reaper runs concurrently, and must collect the child before nextest exits.
deadline = time.monotonic() + 5
while True:
    try:
        os.kill(child, 0)
    except ProcessLookupError:
        break
    assert time.monotonic() < deadline, f"action child {child} was left behind"
    time.sleep(0.01)
sys.exit(7)
""",
    )
    result = subprocess.run(
        [
            "bash",
            "-c",
            '. "$1/env.sh" && cargo-nextest nextest run',
            "bash",
            fixture.state,
        ],
        env=fixture.env(),
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert result.returncode == 7, result.stderr + result.stdout


def test_worker_environment_configures_gungraun_on_reuse(fixture: Fixture) -> None:
    for _ in range(2):
        result = fixture.run()
        assert result.returncode == 0, result.stderr + result.stdout
        for existing in ("", "FOO='two words' BAR"):
            probe = subprocess.run(
                [
                    "bash",
                    "-ec",
                    'source "$1"; source "$1"; test -d "$TMPDIR"; test -w "$TMPDIR"; '
                    """printf '%s\\n' "$GUNGRAUN_ALLOW_ASLR" "$GUNGRAUN_ENVS" "$TMPDIR" """,
                    "_",
                    str(fixture.state / "env.sh"),
                ],
                env=fixture.env(GUNGRAUN_ENVS=existing),
                capture_output=True,
                text=True,
                check=True,
            )
            assert probe.stdout.splitlines() == [
                "yes",
                f"TMPDIR {existing}" if existing else "TMPDIR",
                str(fixture.state / "tmp"),
            ]


def test_worker_home_can_hold_the_pack_when_host_targets_are_unavailable(
    fixture: Fixture,
) -> None:
    (fixture.home / "targets").touch()
    (fixture.home / ".gitconfig").write_text("[user]\nname = fixture\n")
    result = fixture.run()
    assert result.returncode == 0, result.stderr + result.stdout

    found = subprocess.run(
        [
            "bash",
            "-c",
            'source "$1" && mkdir -p "$HOME/targets/count-gate" && '
            'printf "%s\\n" "$HOME" "$DOCKER_CONFIG" "$XDG_CONFIG_HOME"',
            "_",
            str(fixture.state / "env.sh"),
        ],
        env=fixture.env(),
        capture_output=True,
        text=True,
        check=True,
    ).stdout.splitlines()
    home = fixture.state / "home"
    assert found == [
        str(home),
        str(fixture.home / ".docker"),
        str(fixture.home / ".config"),
    ]
    assert (home / "targets/count-gate").is_dir()
    assert (home / ".gitconfig").resolve() == fixture.home / ".gitconfig"


def test_worker_setup_survives_a_count_preflight_mismatch(fixture: Fixture) -> None:
    module = fixture.repo / "tools/src/vellum_tools/cloud_count_setup.py"
    module.touch()
    executable(
        fixture.shims / "python3",
        f"""#!/bin/sh
[ "$*" = "-B -m vellum_tools.cloud_count_setup" ] || exec "{sys.executable}" "$@"
[ -x "$CARGO_HOME/bin/cargo" ] || exit 2
echo 'count preflight: incompatible calibration for debian 13'
exit 125
""",
    )
    result = fixture.run()
    assert result.returncode == 0, result.stderr + result.stdout
    assert "incompatible calibration for debian 13" in result.stdout
    assert "count preflight incomplete" in result.stdout
    assert (fixture.state / "env.sh").is_file()


def test_builds_only_the_ignite_release_current_after_count_preflight(
    fixture: Fixture,
) -> None:
    # A release moves while the worker is still preparing the count tools. Keep
    # the setup checkout on the old revision so it cannot supply the new inputs.
    (fixture.repo / "ignite/Cargo.toml").write_text("[workspace]\n# new Ignite\n")
    (fixture.repo / "ignite/Cargo.lock").write_text("# new lock\nversion = 4\n")
    (fixture.repo / "rust-toolchain.toml").write_text(
        '[toolchain]\nchannel = "1.98.2"\n'
    )
    (fixture.repo / ".cargo").mkdir()
    (fixture.repo / ".cargo/config.toml").write_text("[net]\nretry = 4\n")
    fixture.git("add", ".")
    fixture.git("commit", "-qm", "change Ignite release inputs")
    release = fixture.git("rev-parse", "HEAD")
    fixture.git("reset", "--hard", fixture.commit)
    build_log = fixture.root / "ignite-builds"
    (fixture.repo / "tools/src/vellum_tools/cloud_count_setup.py").touch()
    executable(
        fixture.shims / "python3",
        f"""#!/bin/sh
[ "$*" = "-B -m vellum_tools.cloud_count_setup" ] || exec "{sys.executable}" "$@"
git update-ref refs/ignite/release {release}
""",
    )

    result = fixture.run(FAKE_IGNITE_BUILD_LOG=str(build_log))
    assert result.returncode == 0, result.stderr + result.stdout
    builds = build_log.read_text().splitlines()
    assert sum(line.startswith("build ") for line in builds) == 1
    assert "--locked" in builds[0].split()
    assert builds[1:] == [
        "[workspace]",
        "# new Ignite",
        "# new lock",
        "version = 4",
        "[toolchain]",
        'channel = "1.98.2"',
        "[net]",
        "retry = 4",
    ]
    store = fixture.state / "ignite/bin"
    assert (fixture.state / "bin/ignite").resolve() == store / release / "ignite"
    assert not (store / fixture.commit).exists()
    assert re.findall(
        r"^setup_codex: completed ([\w-]+) \(\+\d+s\)$", result.stdout, re.M
    )[-5:] == [
        "count-preflight",
        "ignite-lookup",
        "ignite-build",
        "ignite-install",
        "environment-ready",
    ]

    retry = fixture.run(FAKE_IGNITE_BUILD_LOG=str(build_log))
    assert retry.returncode == 0, retry.stderr + retry.stdout
    assert "completed ignite-lookup" in retry.stdout
    assert "completed ignite-build" not in retry.stdout
    assert build_log.read_text().splitlines() == builds


def test_worker_counts_find_the_prepared_rust_target(fixture: Fixture) -> None:
    setup = fixture.run()
    assert setup.returncode == 0, setup.stderr + setup.stdout
    channel = "1.98.1"
    # The provisioning script runs in a Linux container. macOS names the same processor
    # `arm64` where Linux says `aarch64`, so the test names the container's processor itself.
    target = bench.count_target("aarch64")
    uname = fixture.shims / "uname"
    uname.unlink()
    executable(uname, '#!/bin/sh\n[ "$*" = -m ] && echo aarch64\n')
    libdir = fixture.state / "rustup" / target / "target lib [fixture]"
    libdir.mkdir(parents=True)
    (libdir / "libstd-fixture.rlib").touch()
    log = fixture.root / "rustup-commands"
    executable(
        fixture.state / "cargo/bin/rustup",
        f"""#!/bin/sh
printf '%s\\n' "$*" >> "$COMMAND_LOG"
[ "$*" = "run {channel} rustc --print target-libdir --target {target}" ] || exit 2
printf '%s\\n' "$TARGET_LIBDIR"
""",
    )
    executable(
        fixture.state / "cargo/bin/gungraun-runner",
        """#!/bin/sh
[ "$1" = --version ] && echo "gungraun-runner 0.20.0"
""",
    )
    executable(
        fixture.state / "cargo/bin/cargo",
        "#!/bin/sh\necho unexpected Cargo invocation >&2\nexit 2\n",
    )
    for _ in range(2):
        result = subprocess.run(
            [
                "bash",
                "-c",
                'source "$1" && eval "$2"',
                "_",
                str(fixture.state / "env.sh"),
                bench.provision_script(channel, "0.20.0"),
            ],
            env=fixture.env(COMMAND_LOG=str(log), TARGET_LIBDIR=str(libdir)),
            capture_output=True,
            text=True,
        )
        assert result.returncode == 0, result.stderr + result.stdout
    assert (
        log.read_text().splitlines()
        == [f"run {channel} rustc --print target-libdir --target {target}"] * 2
    )


def test_provisions_valgrind_from_apt_without_root(fixture: Fixture) -> None:
    result = fixture.run()
    assert result.returncode == 0, result.stderr + result.stdout
    wrapper = fixture.state / "bin/valgrind"
    assert wrapper.is_file()
    assert (fixture.state / "valgrind/version").read_text().strip() == "1:3.24.0-3"
    out = subprocess.run(
        [str(wrapper), "--version"],
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()
    assert out == f"valgrind-3.24.0:{fixture.state / 'valgrind/usr/libexec/valgrind'}"


def make_toolchain_snapshot(
    fixture: Fixture,
    snapshot_dir: Path,
    *,
    targets: tuple[str, ...] = (),
) -> tuple[str, Path]:
    arch = "aarch64" if fixture.arm() else "x86_64"
    name = f"1.98.1-{arch}-unknown-linux-gnu"
    toolchain = snapshot_dir / "rustup/toolchains" / name
    for tool in (
        "cargo",
        "rustc",
        "rustdoc",
        "cargo-fmt",
        "rustfmt",
        "cargo-clippy",
        "clippy-driver",
    ):
        executable(toolchain / "bin" / tool, "#!/bin/sh\necho rustc 1.98.1 fixture\n")
        executable(snapshot_dir / "cargo/bin" / tool, FAKE_CARGO)
    executable(
        snapshot_dir / "cargo/bin/rustup", '#!/bin/sh\n[ "$*" = "default 1.98.1" ]\n'
    )
    for target in targets:
        (toolchain / "lib/rustlib" / target).mkdir(parents=True, exist_ok=True)
    return name, toolchain


def chmod_tree(root: Path, *, writable: bool) -> None:
    # Make directories writable before their contents, and read-only after their contents.
    paths = sorted(root.rglob("*"), key=lambda p: len(p.parts), reverse=not writable)
    paths = [root, *paths] if writable else [*paths, root]
    for path in paths:
        mode = path.stat().st_mode
        if writable:
            path.chmod(mode | 0o200)
        else:
            path.chmod(mode & ~0o222)


def test_reuses_the_pinned_toolchain_from_a_saved_image(fixture: Fixture) -> None:
    targets = ("x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl")
    (fixture.repo / "rust-toolchain.toml").write_text(
        '[toolchain]\nchannel = "1.98.1"\ncomponents = ["rustfmt", "clippy"]\n'
        'targets = ["x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"]\n'
    )
    snapshot_dir = fixture.root / "snapshot"
    name, toolchain = make_toolchain_snapshot(fixture, snapshot_dir, targets=targets)
    chmod_tree(snapshot_dir, writable=False)
    try:
        first = fixture.run(VELLUM_CODEX_IGNITE_CACHE=str(snapshot_dir))
    finally:
        chmod_tree(snapshot_dir, writable=True)
    assert first.returncode == 0, first.stderr + first.stdout
    assert "reusing image Rust 1.98.1" in first.stdout
    assert not (fixture.state / "rustup/args").exists()
    assert (fixture.state / "rustup/toolchains" / name).readlink() == toolchain
    assert (
        fixture.state / "cargo/bin/cargo"
    ).readlink() == snapshot_dir / "cargo/bin/cargo"
    assert (fixture.state / "bin/ignite").is_file()


def test_installs_writable_toolchain_when_readonly_snapshot_lacks_target(
    fixture: Fixture,
) -> None:
    (fixture.repo / "rust-toolchain.toml").write_text(
        '[toolchain]\nchannel = "1.98.1"\ncomponents = ["rustfmt", "clippy"]\n'
        'targets = ["x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"]\n'
    )
    snapshot_dir = fixture.root / "snapshot"
    name, _ = make_toolchain_snapshot(
        fixture, snapshot_dir, targets=("x86_64-unknown-linux-musl",)
    )
    chmod_tree(snapshot_dir, writable=False)
    try:
        first = fixture.run(VELLUM_CODEX_TOOLCHAIN_CACHE=str(snapshot_dir))
        assert first.returncode == 0, first.stderr + first.stdout
        assert "reusing image Rust 1.98.1" not in first.stdout
        assert not (fixture.state / "rustup/toolchains" / name).is_symlink()
        assert not (fixture.state / "cargo/bin/cargo").is_symlink()
        args = (fixture.state / "rustup/args").read_text()
        assert "-t x86_64-unknown-linux-musl" in args
        assert "-t aarch64-unknown-linux-musl" in args
        assert (fixture.state / "bin/ignite").is_file()

        before = snapshot(fixture.state)
        second = fixture.run(VELLUM_CODEX_TOOLCHAIN_CACHE=str(snapshot_dir))
        assert second.returncode == 0, second.stderr + second.stdout
        assert snapshot(fixture.state) == before
    finally:
        chmod_tree(snapshot_dir, writable=True)


def test_rootless_setup_provisions_reference_engines(fixture: Fixture) -> None:
    executable(fixture.shims / "python3", "#!/bin/sh\necho fixture-key\n")
    executable(fixture.shims / "zstd", "#!/bin/sh\nexec gzip -d\n")
    jdk = fixture.mirror / (
        f"OpenJDK21U-jdk_{'aarch64' if fixture.arm() else 'x64'}_linux_hotspot_21.0.13.1_2.tar.gz"
    )
    maven = fixture.mirror / "apache-maven-3.9.12-bin.tar.gz"
    tarball(jdk, {"jdk/bin/javac": b"#!/bin/sh\necho javac 21.0.13.1\n"})
    tarball(maven, {"maven/bin/mvn": b"#!/bin/sh\necho Maven\n"})
    arch = "aarch64" if fixture.arm() else "x86_64"
    with fixture.checksums.open("a") as checksums:
        checksums.write(f"temurin-{arch} {sha(jdk)}\nmaven {sha(maven)}\n")

    archive = fixture.root / "oracle-pack.tar.zst"
    tarball(archive, {"forge/oracles.stamp": b"built"})
    payload = archive.read_bytes()
    part = len(payload) // 5
    requests: list[str | None] = []
    fixture.git("commit", "--allow-empty", "-qm", "new Ignite release")
    new_release = fixture.git("rev-parse", "HEAD")

    class ArtifactHandler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            if self.path != "/sample/api/artifacts/oracles-fixture-key.tar.zst":
                self.send_error(404)
                return
            byte_range = self.headers.get("Range")
            requests.append(byte_range)
            start = part * (len(requests) - 1)
            expected = f"bytes={start}-" if start else None
            if byte_range != expected:
                self.send_error(400, "wrong resume offset")
                return
            if start:
                self.send_response(206)
                self.send_header(
                    "Content-Range", f"bytes {start}-{len(payload) - 1}/{len(payload)}"
                )
            else:
                self.send_response(200)
            self.send_header("Content-Length", str(len(payload) - start))
            self.end_headers()
            # Four connections close early before the fifth reaches the end of the file.
            end = start + part if len(requests) < 5 else len(payload)
            if end == len(payload):
                fixture.git("update-ref", "refs/ignite/release", new_release)
            self.wfile.write(payload[start:end])

    executable(fixture.repo / "tools/src/vellum_tools/oracle_pack.py", "")
    with HTTPServer(("127.0.0.1", 0), ArtifactHandler) as hub:
        with (fixture.repo / "ignite.toml").open("a") as config:
            config.write(
                f'\n[hub]\nproject = "sample"\npublic_url = "http://127.0.0.1:{hub.server_port}"\n'
            )
        thread = Thread(target=hub.serve_forever)
        thread.start()
        try:
            first = fixture.run(NO_PROXY="127.0.0.1")
        finally:
            hub.shutdown()
            thread.join()

    assert first.returncode == 0, first.stderr + first.stdout
    assert requests == [None, *(f"bytes={part * chunk}-" for chunk in range(1, 5))]
    assert "setup_codex: oracle path download" in first.stdout
    assert "retrying the oracle archive in oracles-download" in first.stdout
    state = fixture.state
    assert (
        state / "bin/ignite"
    ).readlink() == state / "ignite/bin" / new_release / "ignite"
    assert not (state / "ignite/bin" / fixture.commit).exists()
    assert (state / "cache/oracles/forge/oracles.stamp").read_text() == "built"
    assert (state / "cache/oracles/.oracles-fixture-key").is_file()
    probe = subprocess.run(
        [
            "bash",
            "-c",
            '. "$1/env.sh"; . "$1/env.sh"; '
            '"$JAVA_HOME/bin/javac" -version; mvn; printf \'%s\\n\' "$JDK_JAVA_OPTIONS"',
            "bash",
            str(state),
        ],
        env=fixture.env(JDK_JAVA_OPTIONS="-XX:+UseSerialGC"),
        capture_output=True,
        text=True,
        check=True,
    )
    assert probe.stdout.splitlines() == [
        "javac 21.0.13.1",
        "Maven",
        f'-XX:+UseSerialGC -Djava.io.tmpdir="{state / "tmp"}"',
    ]

    before = snapshot(state)
    second = fixture.run()
    assert second.returncode == 0, second.stderr + second.stdout
    assert "setup_codex: oracle path local" in second.stdout
    assert snapshot(state) == before


def test_a_stale_key_is_replaced_from_the_local_archive(fixture: Fixture) -> None:
    executable(fixture.shims / "python3", "#!/bin/sh\necho fixture-key\n")
    executable(fixture.shims / "zstd", "#!/bin/sh\nexec gzip -d\n")
    jdk = fixture.root / "jvm/java-21-openjdk-fixture"
    executable(jdk / "bin/javac", "#!/bin/sh\necho javac 21.0.13.1\n")
    executable(fixture.shims / "mvn", "#!/bin/sh\necho Maven\n")
    executable(fixture.repo / "tools/src/vellum_tools/oracle_pack.py", "")
    cache = fixture.state / "cache/oracles"
    cache.mkdir(parents=True)
    (cache / ".oracles-older-key").touch()

    with DownloadsAndHub(fixture) as served:
        missing = fixture.run(**served.env())
    assert missing.returncode != 0
    assert "failed oracles-download" in served.steps()

    work = fixture.state / "work"
    tarball(work / "oracles-fixture-key.tar.zst", {"forge/oracles.stamp": b"local"})
    (work / "oracles-fixture-key.tar.zst.downloaded").touch()
    with DownloadsAndHub(fixture) as served:
        result = fixture.run(**served.env())

    assert result.returncode == 0, result.stderr + result.stdout
    assert "completed oracles-archive" in served.steps()
    assert not [name for name, _ in served.fetched if name.startswith("oracles")]
    assert (cache / "forge/oracles.stamp").read_text() == "local"
    assert [path.name for path in cache.glob(".oracles-*")] == [".oracles-fixture-key"]


def test_maven_egress_environment_preserves_user_settings(fixture: Fixture) -> None:
    (fixture.home / "targets").touch()
    settings = fixture.home / ".m2" / "settings.xml"
    settings.parent.mkdir()
    original = "<settings><offline>true</offline></settings>"
    settings.write_text(original)
    proxy = "http://proxy-user:fixture-secret@proxy.example:8080"
    result = fixture.run(HTTPS_PROXY=proxy)
    assert result.returncode == 0, result.stderr + result.stdout

    env_script = fixture.state / "env.sh"
    for value in (env_script.read_text(), result.stdout, result.stderr):
        assert "fixture-secret" not in value
    assert settings.read_text() == original
    probe = subprocess.run(
        [
            "bash",
            "-c",
            '. "$1"; . "$1"; printf "%s\\n" "$VELLUM_CODEX_MAVEN_TRUST_STORE" '
            '"$VELLUM_CODEX_MAVEN_USER_SETTINGS" "$HOME"; test "$HTTPS_PROXY" = "$2"',
            "bash",
            str(env_script),
            proxy,
        ],
        env=fixture.env(HTTPS_PROXY=proxy),
        capture_output=True,
        text=True,
        check=True,
    )
    assert probe.stdout.splitlines() == [
        "/etc/ssl/certs/java/cacerts",
        str(settings),
        str(fixture.state / "home"),
    ]


def test_package_download_uses_private_indexes_when_system_has_none(
    fixture: Fixture,
) -> None:
    first = fixture.run(FAKE_APT_NO_INDEX="1")
    assert first.returncode == 0, first.stderr + first.stdout
    assert "refreshing signed APT metadata for libasound2-dev" in first.stdout
    assert (fixture.state / "apt/lists/fixture-packages").is_file()
    assert (fixture.state / "pkgconfig/alsa.pc").is_file()

    second = fixture.run(FAKE_APT_NO_INDEX="1")
    assert second.returncode == 0, second.stderr + second.stdout
    assert "refreshing signed APT metadata" not in second.stdout


def test_system_commands_ignore_a_wrapper_first_on_path(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # A cloud container puts an rm guard first on PATH. It exits 127 unless it finds
    # another rm on PATH, which the fixture's one-folder PATH never has.
    guard = tmp_path / "guard"
    guard.mkdir()
    executable(guard / "rm", "#!/bin/sh\nexit 127\n")
    monkeypatch.setenv("PATH", f"{guard}:{os.environ['PATH']}")
    root = tmp_path / "fixture-root"
    root.mkdir()
    fixture = Fixture(root)
    assert (fixture.shims / "rm").resolve() != (guard / "rm").resolve()
    result = fixture.run()
    assert result.returncode == 0, result.stderr + result.stdout


def test_missing_command_is_named(fixture: Fixture) -> None:
    (fixture.shims / "pkg-config").unlink()
    result = fixture.run()
    assert result.returncode != 0
    assert "missing required command(s): pkg-config" in result.stderr
    assert not (fixture.state / "cargo").exists()


def test_missing_alsa_runtime_is_named(fixture: Fixture) -> None:
    result = fixture.run(FAKE_NO_ALSA_RUNTIME="1")
    assert result.returncode != 0
    assert "missing package libasound2" in result.stderr


def test_worker_links_libudev_from_the_matching_development_package(
    fixture: Fixture,
) -> None:
    if sys.platform != "linux":
        pytest.skip("links an ELF shared library")
    cc = shutil.which("cc")
    pkg_config = shutil.which("pkg-config")
    if cc is None or pkg_config is None:
        pytest.skip("linking the fixture requires cc and pkg-config")
    runtime_source = fixture.root / "runtime.c"
    runtime_source.write_text("int fixture_udev_version(void) { return 255; }\n")
    subprocess.run(
        [
            cc,
            "-shared",
            "-fPIC",
            "-Wl,-soname,libudev.so.1",
            str(runtime_source),
            "-o",
            str(fixture.udev_runtime),
        ],
        check=True,
        capture_output=True,
        text=True,
    )
    pkg_config_shim = fixture.shims / "pkg-config"
    pkg_config_shim.unlink()
    pkg_config_shim.symlink_to(pkg_config)
    env = {"PKG_CONFIG_LIBDIR": str(fixture.system_pc)}
    setup = fixture.run(**env)
    assert setup.returncode == 0, setup.stdout + setup.stderr

    probe = fixture.root / "probe.c"
    probe.write_text(
        "#include <libudev.h>\n"
        "int main(void) { return fixture_udev_version() == 255 ? 0 : 1; }\n"
    )
    # Use the host compiler's assembler and linker after resolving flags in the worker.
    # The fixture's image library is outside the host loader's search path.
    worker = subprocess.run(
        [
            "bash",
            "-ec",
            'source "$1"; flags=$(pkg-config --cflags --libs libudev); '
            'PATH="$6" "$2" "$3" $flags -o "$4"; LD_LIBRARY_PATH="$5" "$4"',
            "worker",
            str(fixture.state / "env.sh"),
            cc,
            str(probe),
            str(fixture.root / "probe"),
            str(fixture.udev_runtime.parent),
            os.environ["PATH"],
        ],
        env=fixture.env(**env),
        capture_output=True,
        text=True,
    )
    assert worker.returncode == 0, worker.stdout + worker.stderr


def test_reuses_libudev_metadata_already_in_the_image(fixture: Fixture) -> None:
    (fixture.system_pc / "libudev.pc").write_text(UDEV_PC)
    setup = fixture.run(FAKE_NO_UDEV_DEV="1")
    assert setup.returncode == 0, setup.stdout + setup.stderr
    assert not (fixture.state / "pkgconfig/libudev.pc").exists()


def test_unavailable_matching_libudev_package_is_named(fixture: Fixture) -> None:
    setup = fixture.run(FAKE_NO_UDEV_DEV="1")
    assert setup.returncode != 0
    assert (
        f"refreshing signed APT metadata for libudev-dev:amd64={UDEV_VERSION}"
        in setup.stdout
    )
    assert f"apt-get download libudev-dev:amd64={UDEV_VERSION} failed" in setup.stderr


def test_changed_download_is_refused(fixture: Fixture) -> None:
    (fixture.mirror / "rustup-init").write_text("#!/bin/sh\necho tampered\n")
    result = fixture.run()
    assert result.returncode != 0
    assert "expected" in result.stderr and "SHA-256" in result.stderr
    assert not (fixture.state / "cargo/bin/cargo").exists()


@pytest.mark.parametrize(
    ("statuses", "requests", "failure"),
    [
        ([503], 2, None),
        ([404], 1, "404"),
        ([503] * 4, 4, "503"),
    ],
    ids=["transient", "permanent", "exhausted"],
)
def test_pinned_download_retries_only_transient_failures(
    fixture: Fixture, statuses: list[int], requests: int, failure: str | None
) -> None:
    pending = list(statuses)
    seen: list[str] = []

    class FlakyHandler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            name = self.path.lstrip("/")
            if name.startswith("just-"):
                seen.append(name)
                if pending:
                    status = pending.pop(0)
                    self.send_response(status)
                    # curl waits this long before it retries, in place of its backoff.
                    self.send_header("Retry-After", "1")
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
            data = (fixture.mirror / name).read_bytes()
            self.send_response(200)
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

    with HTTPServer(("127.0.0.1", 0), FlakyHandler) as server:
        thread = Thread(target=server.serve_forever)
        thread.start()
        try:
            result = fixture.run(
                CODEX_MIRROR=f"http://127.0.0.1:{server.server_port}",
                NO_PROXY="127.0.0.1",
            )
        finally:
            server.shutdown()
            thread.join()

    assert len(seen) == requests, result.stderr
    installed = fixture.state / "bin/just"
    if failure is None:
        assert result.returncode == 0, result.stderr + result.stdout
        assert installed.is_file()
    else:
        assert result.returncode != 0
        assert "cannot download just-" in result.stderr
        assert failure in result.stderr
        assert not installed.exists()
        assert not list((fixture.state / "work").glob("download.*"))


@pytest.mark.parametrize(
    ("failures", "expected_attempts", "message", "succeeds"),
    [
        (
            1,
            2,
            "error: http request returned an unsuccessful status code: 503",
            True,
        ),
        (
            1,
            1,
            "error: http request returned an unsuccessful status code: 404",
            False,
        ),
        (
            5,
            4,
            "error: http request returned an unsuccessful status code: 503",
            False,
        ),
    ],
    ids=[
        "transient_then_succeed",
        "permanent_fails_immediately",
        "transient_exhausted",
    ],
)
def test_rustup_init_retries_only_transient_failures(
    fixture: Fixture,
    failures: int,
    expected_attempts: int,
    message: str,
    succeeds: bool,
) -> None:
    attempts_file = fixture.root / "rustup-attempts"
    flaky_rustup = executable(
        fixture.mirror / "rustup-init",
        f"""#!/bin/sh
count=0
[ -f "{attempts_file}" ] && count=$(cat "{attempts_file}")
count=$((count + 1))
echo "$count" > "{attempts_file}"
if [ "$count" -le {failures} ]; then
  echo "{message}" >&2
  exit 1
fi
{FAKE_RUSTUP_INIT.removeprefix("#!/bin/sh\n")}
""",
    )
    arch = "aarch64" if os.uname().machine in {"aarch64", "arm64"} else "x86_64"
    lines = [
        line
        for line in fixture.checksums.read_text().splitlines()
        if not line.startswith(f"rustup-{arch} ")
    ]
    lines.append(f"rustup-{arch} {sha(flaky_rustup)}")
    fixture.checksums.write_text("\n".join(lines) + "\n")

    result = fixture.run(CODEX_RUSTUP_RETRY_DELAY="0")

    attempts = int(attempts_file.read_text().strip())
    assert attempts == expected_attempts, result.stdout + result.stderr
    if succeeds:
        assert result.returncode == 0, result.stdout + result.stderr
        assert (fixture.state / "cargo/bin/cargo").is_file()
        assert "retrying in 0s" in result.stdout
    else:
        assert result.returncode != 0
        assert "rustup-init failed" in result.stderr
        assert "failed step: install-toolchain" in result.stderr
        assert message in (fixture.state / "work/rustup-init.log").read_text()
        assert message not in result.stdout + result.stderr
        assert not (fixture.state / "cargo/bin/cargo").exists()


@pytest.mark.skipif(RUNS_AS_ROOT, reason="root can write any folder")
def test_unwritable_directory_is_named(fixture: Fixture) -> None:
    locked = fixture.root / "locked"
    locked.mkdir()
    locked.chmod(0o500)
    try:
        result = fixture.run(IGNITE_HOME=str(locked / "ignite"))
    finally:
        locked.chmod(0o700)
    assert result.returncode != 0
    assert f"{locked}/ignite/bin is not writable" in result.stderr
    assert "IGNITE_HOME" in result.stderr


@pytest.mark.skipif(RUNS_AS_ROOT, reason="root can write any folder")
def test_unavailable_alias_fails_loudly(fixture: Fixture) -> None:
    locked = fixture.root / "locked-alias"
    locked.mkdir()
    locked.chmod(0o500)
    alias = locked / "cargo-alias"
    try:
        result = fixture.run(VELLUM_CLOUD_CARGO_ALIAS=str(alias))
        assert result.returncode != 0
        assert f"cannot link {alias}" in result.stderr
    finally:
        locked.chmod(0o700)


def test_non_symlink_alias_fails_loudly(fixture: Fixture) -> None:
    alias = fixture.root / "cargo-alias"
    alias.mkdir()
    result = fixture.run(VELLUM_CLOUD_CARGO_ALIAS=str(alias))
    assert result.returncode != 0
    assert f"{alias} already exists and is not a symlink" in result.stderr


@pytest.mark.skipif(RUNS_AS_ROOT, reason="root can write any folder")
def test_env_fails_loudly_when_alias_cannot_be_linked(fixture: Fixture) -> None:
    parent = fixture.root / "alias-parent"
    parent.mkdir()
    alias = parent / "cargo-alias"
    result = fixture.run(VELLUM_CLOUD_CARGO_ALIAS=str(alias))
    assert result.returncode == 0, result.stderr + result.stdout
    alias.unlink()
    parent.chmod(0o500)
    try:
        probe = subprocess.run(
            ["bash", "-c", f'. "{fixture.state}/env.sh"'],
            env=fixture.env(VELLUM_CLOUD_CARGO_ALIAS=str(alias)),
            capture_output=True,
            text=True,
        )
        assert probe.returncode != 0
        assert f"cannot link {alias}" in probe.stderr
    finally:
        parent.chmod(0o700)


@pytest.mark.skipif(RUNS_AS_ROOT, reason="root can write any folder")
def test_setup_and_env_succeed_with_read_only_tmp_and_nested_scratch_alias(
    fixture: Fixture,
) -> None:
    readonly_tmp = fixture.root / "ro-tmp"
    readonly_tmp.mkdir()
    readonly_tmp.chmod(0o500)
    alias = fixture.root / "workspace/scratch/ignite-cloud-cargo-home"
    try:
        result = fixture.run(
            TMPDIR=str(readonly_tmp),
            VELLUM_CLOUD_CARGO_ALIAS=str(alias),
        )
        assert result.returncode == 0, result.stderr + result.stdout
        assert alias.is_symlink()
        assert alias.resolve() == (fixture.state / "cargo").resolve()

        alias.unlink()
        probe = subprocess.run(
            ["bash", "-c", f'. "{fixture.state}/env.sh" && printf "%s" "$CARGO_HOME"'],
            env=fixture.env(
                TMPDIR=str(readonly_tmp),
                VELLUM_CLOUD_CARGO_ALIAS=str(alias),
            ),
            capture_output=True,
            text=True,
        )
        assert probe.returncode == 0, probe.stderr + probe.stdout
        assert probe.stdout == str(alias)
        assert alias.is_symlink()
        assert alias.resolve() == (fixture.state / "cargo").resolve()
    finally:
        readonly_tmp.chmod(0o700)


def test_mirror_serves_oracles_and_ignite_and_skips_incompatible_binary(
    fixture: Fixture,
) -> None:
    executable(fixture.shims / "python3", "#!/bin/sh\necho fixture-key\n")
    jdk = fixture.mirror / (
        f"OpenJDK21U-jdk_{'aarch64' if fixture.arm() else 'x64'}_linux_hotspot_21.0.13.1_2.tar.gz"
    )
    maven = fixture.mirror / "apache-maven-3.9.12-bin.tar.gz"
    tarball(jdk, {"jdk/bin/javac": b"#!/bin/sh\necho javac 21.0.13.1\n"})
    tarball(maven, {"maven/bin/mvn": b"#!/bin/sh\necho Maven\n"})
    arch = "aarch64" if fixture.arm() else "x86_64"
    with fixture.checksums.open("a") as checksums:
        checksums.write(f"temurin-{arch} {sha(jdk)}\nmaven {sha(maven)}\n")

    oracle_archive = fixture.root / "oracles.tar.zst"
    tarball(oracle_archive, {"forge/oracles.stamp": b"mirrored"})
    oracle_bytes = oracle_archive.read_bytes()
    split = len(oracle_bytes) // 2

    ignite_ok = fixture.root / "ignite-ok.tar.zst"
    tarball(ignite_ok, {"ignite": b"#!/bin/sh\necho ignite 1.0.0\n"})
    ignite_ok_bytes = ignite_ok.read_bytes()

    ignite_bad = fixture.root / "ignite-bad.tar.zst"
    tarball(ignite_bad, {"ignite": b"#!/bin/sh\nexit 1\n"})
    ignite_bad_bytes = ignite_bad.read_bytes()

    files: dict[str, bytes] = {
        "/oracles-fixture-key.tar.zst.part-00": oracle_bytes[:split],
        "/oracles-fixture-key.tar.zst.part-01": oracle_bytes[split:],
        "/oracles-fixture-key.tar.zst.parts": (
            f"oracles-fixture-key.tar.zst.part-00 {split}\n"
            f"oracles-fixture-key.tar.zst.part-01 {len(oracle_bytes) - split}\n"
        ).encode(),
        f"/ignite-linux-{fixture.commit}.tar.zst.part-00": ignite_ok_bytes,
        f"/ignite-linux-{fixture.commit}.tar.zst.parts": (
            f"ignite-linux-{fixture.commit}.tar.zst.part-00 {len(ignite_ok_bytes)}\n"
        ).encode(),
    }

    asked: list[tuple[str, str | None]] = []

    class MirrorHandler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            data = files.get(self.path)
            if data is None:
                self.send_error(404)
                return
            byte_range = self.headers.get("Range")
            asked.append((self.path, byte_range))
            start = int(byte_range[6:-1]) if byte_range else 0
            self.send_response(206 if byte_range else 200)
            if byte_range:
                self.send_header(
                    "Content-Range", f"bytes {start}-{len(data) - 1}/{len(data)}"
                )
            self.send_header("Content-Length", str(len(data) - start))
            self.end_headers()
            # The first transfer of one oracle part is cut off after ten bytes.
            cut = self.path.endswith("fixture-key.tar.zst.part-01") and not start
            self.wfile.write(data[:10] if cut else data[start:])

    executable(fixture.repo / "tools/src/vellum_tools/oracle_pack.py", "")
    with HTTPServer(("127.0.0.1", 0), MirrorHandler) as server:
        base = f"http://127.0.0.1:{server.server_port}"
        with (fixture.repo / "ignite.toml").open("a") as config:
            config.write(
                f'\n[hub]\nproject = "sample"\npublic_url = "{base}/missing"\n'
                f'\n[hub.mirror]\nurl = "{base}"\n'
            )
        thread = Thread(target=server.serve_forever)
        thread.start()
        try:
            first = fixture.run(NO_PROXY="127.0.0.1")
            assert first.returncode == 0, first.stderr + first.stdout
            assert "setup_codex: oracle path download" in first.stdout
            assert "in oracles-download (attempt 2)" in first.stdout
            assert (
                fixture.state / "cache/oracles/forge/oracles.stamp"
            ).read_text() == "mirrored"
            assert f"ignite {fixture.commit} downloaded from the mirror" in first.stdout
            # Only the rest of the interrupted part is downloaded again.
            oracles = "/oracles-fixture-key.tar.zst.part-0"
            assert sorted(
                (a for a in asked if a[0].startswith(oracles)), key=str
            ) == sorted(
                [
                    (f"{oracles}0", None),
                    (f"{oracles}1", None),
                    (f"{oracles}1", "bytes=10-"),
                ],
                key=str,
            )
            assert not list((fixture.state / "work").glob("mirror-*"))

            # An incompatible mirrored binary (--version fails) is discarded and built from source.
            (fixture.state / "ignite/bin" / fixture.commit / "ignite").unlink()
            files[f"/ignite-linux-{fixture.commit}.tar.zst.part-00"] = ignite_bad_bytes
            files[f"/ignite-linux-{fixture.commit}.tar.zst.parts"] = (
                f"ignite-linux-{fixture.commit}.tar.zst.part-00 {len(ignite_bad_bytes)}\n"
            ).encode()
            second = fixture.run(NO_PROXY="127.0.0.1")
            assert second.returncode == 0, second.stderr + second.stdout
            assert "downloaded from the mirror" not in second.stdout
            assert (fixture.state / "ignite/bin" / fixture.commit / "ignite").is_file()
        finally:
            server.shutdown()
            thread.join()


LAUNCH_CODE = "igcc_0123abcd"


class DownloadsAndHub:
    """Serves the fixture's downloads with byte ranges, and records the setup reports. The first
    `cuts` transfers of the file whose name starts with `cut` end after `chunk` bytes.
    """

    def __init__(
        self, fixture: Fixture, *, cut: str = "", chunk: int = 0, cuts: int = 0
    ) -> None:
        self.fetched: list[tuple[str, str | None]] = []
        self.reports: list[dict[str, object]] = []
        self.sent: dict[str, int] = {}
        outer = self
        left = [cuts]

        class Handler(BaseHTTPRequestHandler):
            def do_GET(self) -> None:
                name = self.path.lstrip("/")
                byte_range = self.headers.get("Range")
                outer.fetched.append((name, byte_range))
                data = (fixture.mirror / name).read_bytes()
                start = int(byte_range[6:-1]) if byte_range else 0
                self.send_response(206 if byte_range else 200)
                if byte_range:
                    self.send_header(
                        "Content-Range", f"bytes {start}-{len(data) - 1}/{len(data)}"
                    )
                self.send_header("Content-Length", str(len(data) - start))
                self.end_headers()
                body = data[start:]
                if cut and name.startswith(cut) and left[0]:
                    left[0] -= 1
                    body = body[:chunk]
                outer.sent[name] = outer.sent.get(name, 0) + len(body)
                self.wfile.write(body)

            def do_POST(self) -> None:
                assert self.path == "/cloud/v1/setup"
                body = self.rfile.read(int(self.headers["Content-Length"]))
                outer.reports.append(json.loads(body))
                self.send_response(200)
                self.send_header("Content-Length", "2")
                self.end_headers()
                self.wfile.write(b"{}")

        self.server: HTTPServer = HTTPServer(("127.0.0.1", 0), Handler)
        self.thread: Thread = Thread(target=self.server.serve_forever)

    def __enter__(self) -> "DownloadsAndHub":
        self.thread.start()
        return self

    def __exit__(self, *_: object) -> None:
        self.server.shutdown()
        self.thread.join()
        self.server.server_close()

    def env(self) -> dict[str, str]:
        url = f"http://127.0.0.1:{self.server.server_port}"
        return {
            "CODEX_MIRROR": url,
            "NO_PROXY": "127.0.0.1",
            "IGNITE_LAUNCH_CODE": LAUNCH_CODE,
            "IGNITE_LAUNCH_HUB": url,
        }

    def steps(self) -> list[str]:
        assert all(report["code"] == LAUNCH_CODE for report in self.reports)
        return [f"{report['state']} {report['step']}" for report in self.reports]


@pytest.mark.parametrize(
    ("missing_component", "changed_dependency"),
    [(False, False), (True, False), (False, True)],
    ids=["complete-image", "missing-component", "changed-dependency"],
)
def test_rust_setup_uses_image_cache_before_network(
    fixture: Fixture, missing_component: bool, changed_dependency: bool
) -> None:
    image = fixture.root / "image-state"
    _, toolchain = make_toolchain_snapshot(fixture, image)
    if missing_component:
        (toolchain / "bin/rustfmt").unlink()
    (fixture.repo / "Cargo.toml").write_text("[workspace]\n")
    lock = fixture.repo / "Cargo.lock"
    lock.write_text("# changed\n" if changed_dependency else "# image\n")
    saved = image / "cargo/registry"
    (saved / "index").mkdir(parents=True)
    (saved / "index/fixture").touch()
    (saved / "cache").mkdir()
    (saved / "cache/fixture.lock").write_text("# image\n")
    calls = fixture.root / "cargo-calls"

    chmod_tree(image, writable=False)
    try:
        with DownloadsAndHub(fixture) as served:
            result = fixture.run(
                **served.env(),
                VELLUM_CODEX_TOOLCHAIN_CACHE=str(image),
                VELLUM_CODEX_IGNITE_CACHE=str(image),
                FAKE_CARGO_FETCH_LOG=str(calls),
            )
        assert result.returncode == 0, result.stderr + result.stdout
        assert (saved / "cache/fixture.lock").read_text() == "# image\n"
        assert (fixture.state / "cargo/registry/cache/fixture.lock").read_text() == (
            lock.read_text()
        )
    finally:
        chmod_tree(image, writable=True)

    assert sum(name == "rustup-init" for name, _ in served.fetched) == int(
        missing_component
    )
    assert (fixture.state / "rustup/args").exists() == missing_component
    assert calls.read_text().splitlines() == (
        ["offline", "online"] if changed_dependency else ["offline"]
    )
    assert served.steps()[:3] == [
        "completed prerequisites",
        "completed install-toolchain",
        "completed fetch-cargo",
    ]


def test_cargo_fetch_failure_reports_only_its_step_and_elapsed_time(
    fixture: Fixture,
) -> None:
    (fixture.repo / "Cargo.toml").write_text("[workspace]\n")
    (fixture.repo / "Cargo.lock").write_text("# lock\n")
    private_diagnostic = "private-registry-credential"
    with DownloadsAndHub(fixture) as served:
        result = fixture.run(**served.env(), FAKE_CARGO_FETCH_ERROR=private_diagnostic)
    assert result.returncode != 0
    assert "failed step: fetch-cargo" in result.stderr
    assert "last completed stage: install-toolchain" in result.stderr
    assert private_diagnostic not in result.stdout + result.stderr
    assert LAUNCH_CODE not in result.stdout + result.stderr
    assert private_diagnostic in (fixture.state / "work/cargo-fetch.log").read_text()
    assert served.steps() == [
        "completed prerequisites",
        "completed install-toolchain",
        "failed fetch-cargo",
    ]
    assert set(served.reports[-1]) == {"code", "state", "step", "seconds"}


def test_an_interrupted_download_resumes_on_a_repeated_setup(fixture: Fixture) -> None:
    just = next(fixture.mirror.glob("just-*.tar.gz"))
    size = just.stat().st_size
    chunk = size // 5
    with DownloadsAndHub(fixture, cut="just-", chunk=chunk, cuts=3) as served:
        first = fixture.run(**served.env())
        assert first.returncode != 0
        assert "setup_codex: failed step: build-tools" in first.stderr
        assert not (fixture.state / "bin/just").exists()
        interrupted = [
            "completed prerequisites",
            "completed install-toolchain",
            "completed fetch-cargo",
            "retrying build-tools",
            "retrying build-tools",
            "failed build-tools",
        ]
        assert served.steps() == interrupted
        assert [r.get("attempt") for r in served.reports[3:5]] == [2, 3]

        second = fixture.run(**served.env())
        assert second.returncode == 0, second.stderr + second.stdout
        assert LAUNCH_CODE not in first.stdout + first.stderr + second.stdout

        third = fixture.run(**served.env())
        assert third.returncode == 0, third.stderr + third.stdout

    # Every byte is served once: the second run asks only for the rest of the archive, and no run
    # downloads a finished file again.
    assert [asked for name, asked in served.fetched if name == just.name] == [
        None,
        *(f"bytes={chunk * done}-" for done in range(1, 4)),
    ]
    assert served.sent[just.name] == size
    others = [name for name, _ in served.fetched if name != just.name]
    assert sorted(others) == sorted(set(others))
    completed = [
        "completed prerequisites",
        "completed install-toolchain",
        "completed fetch-cargo",
        "completed build-tools",
        "completed reference-engines",
        "completed ignite-lookup",
        "completed ignite-build",
        "completed ignite-install",
        "completed environment-ready",
    ]
    repeated = [step for step in completed if step != "completed ignite-build"]
    assert served.steps() == [*interrupted, *completed, *repeated]


def test_a_partial_download_of_other_bytes_is_fetched_again(fixture: Fixture) -> None:
    arch = "aarch64" if fixture.arm() else "x86_64"
    just = next(fixture.mirror.glob("just-*.tar.gz"))
    work = fixture.state / "work"
    work.mkdir(parents=True)
    (work / f"partial-just-{arch}-{sha(just)}").write_bytes(b"other")
    with DownloadsAndHub(fixture) as served:
        result = fixture.run(**served.env())
    assert result.returncode == 0, result.stderr + result.stdout
    asked = [asked for name, asked in served.fetched if name == just.name]
    assert asked == ["bytes=5-", None]
    assert (fixture.state / "bin/just").is_file()


@pytest.mark.parametrize("current", [True, False])
def test_worker_reuses_the_published_tools_only_at_the_pinned_versions(
    fixture: Fixture, current: bool
) -> None:
    executable(fixture.shims / "python3", "#!/bin/sh\necho fixture-key\n")
    executable(fixture.repo / "tools/src/vellum_tools/oracle_pack.py", "")
    jdk = fixture.mirror / (
        f"OpenJDK21U-jdk_{'aarch64' if fixture.arm() else 'x64'}_linux_hotspot_21.0.13.1_2.tar.gz"
    )
    maven = fixture.mirror / "apache-maven-3.9.12-bin.tar.gz"
    tarball(jdk, {"jdk/bin/javac": b"#!/bin/sh\necho javac 21.0.13.1\n"})
    tarball(maven, {"maven/bin/mvn": b"#!/bin/sh\necho Maven\n"})
    arch = "aarch64" if fixture.arm() else "x86_64"
    with fixture.checksums.open("a") as checksums:
        checksums.write(f"temurin-{arch} {sha(jdk)}\nmaven {sha(maven)}\n")

    image = fixture.root / "image-state"
    versions = {"just": "1.59.0", "uv": "0.13.12", "cargo-nextest": "0.9.149"}
    for name, version in versions.items():
        found = version if current else f"{version}9"
        executable(image / "bin" / name, f"#!/bin/sh\necho {name} {found}\n")
    java = "21.0.13.1" if current else "17.0.1"
    executable(image / "jdk/bin/javac", f"#!/bin/sh\necho javac {java}\n")
    executable(image / "maven/bin/mvn", "#!/bin/sh\necho Maven\n")
    core = "3.9.12" if current else "3.8.1"
    (image / "maven/lib").mkdir()
    (image / f"maven/lib/maven-core-{core}.jar").touch()
    oracles = image / "cache/oracles"
    (oracles / "forge").mkdir(parents=True)
    (oracles / "forge/oracles.stamp").write_text("published")
    key = "fixture-key" if current else "older-key"
    (oracles / f".oracles-{key}").touch()

    chmod_tree(image, writable=False)
    try:
        with DownloadsAndHub(fixture) as served:
            result = fixture.run(**served.env(), VELLUM_CODEX_IGNITE_CACHE=str(image))
    finally:
        chmod_tree(image, writable=True)
    fetched = {name for name, _ in served.fetched}
    if not current:
        # Every tool is downloaded, and then the fixture has no oracle pack to serve.
        assert fetched == {path.name for path in fixture.mirror.iterdir()}
        assert "failed oracles-download" in served.steps()
        assert "completed oracles-image" not in served.steps()
        return
    assert result.returncode == 0, result.stderr + result.stdout
    assert fetched == {"rustup-init"}
    assert "completed oracles-image" in served.steps()
    state = fixture.state
    for name in versions:
        assert (state / "bin" / name).is_file()
    copied = state / "cache/oracles/forge/oracles.stamp"
    assert copied.read_text() == "published"
    assert os.access(copied, os.W_OK) and os.access(copied.parent, os.W_OK)
    assert f"export JAVA_HOME='{image}/jdk'" in (state / "env.sh").read_text()
    assert (state / "maven/bin/mvn").is_file()


def test_zstd_and_cargo_fetch_when_oracles_already_unpacked(fixture: Fixture) -> None:
    executable(fixture.shims / "python3", "#!/bin/sh\necho fixture-key\n")
    jdk = fixture.mirror / (
        f"OpenJDK21U-jdk_{'aarch64' if fixture.arm() else 'x64'}_linux_hotspot_21.0.13.1_2.tar.gz"
    )
    maven = fixture.mirror / "apache-maven-3.9.12-bin.tar.gz"
    tarball(jdk, {"jdk/bin/javac": b"#!/bin/sh\necho javac 21.0.13.1\n"})
    tarball(maven, {"maven/bin/mvn": b"#!/bin/sh\necho Maven\n"})
    arch = "aarch64" if fixture.arm() else "x86_64"
    with fixture.checksums.open("a") as checksums:
        checksums.write(f"temurin-{arch} {sha(jdk)}\nmaven {sha(maven)}\n")

    executable(fixture.repo / "tools/src/vellum_tools/oracle_pack.py", "")
    (fixture.repo / "Cargo.toml").write_text("[workspace]\n")
    (fixture.repo / "Cargo.lock").write_text("# lock\n")
    (fixture.state / "cache/oracles").mkdir(parents=True)
    (fixture.state / "cache/oracles/.oracles-fixture-key").write_text("")

    fetch_cwd = fixture.root / "fetch-cwd"
    first = fixture.run(FAKE_CARGO_FETCH_CWD=str(fetch_cwd))
    assert first.returncode == 0, first.stderr + first.stdout
    assert (fixture.state / "bin/zstd").is_file()
    assert "cargo fetch" in first.stdout
    assert Path(fetch_cwd.read_text().strip()).resolve() == fixture.repo.resolve()

    before = snapshot(fixture.state)
    second = fixture.run()
    assert second.returncode == 0, second.stderr + second.stdout
    assert snapshot(fixture.state) == before


def _worker_setup_script() -> str:
    config_path = Path(__file__).resolve().parents[2] / "ignite.toml"
    config = tomllib.loads(config_path.read_text())
    worker_setup = config["pool"]["cloud"]["codex"]["worker_setup"]
    match = re.search(r"```bash\n(.*?)\n```", worker_setup, re.DOTALL)
    assert match is not None, "ignite.toml worker_setup must contain a ```bash block"
    return match.group(1)


def _run_setup_before_claim(
    cwd: Path, env: dict[str, str]
) -> subprocess.CompletedProcess[str]:
    script = (
        _worker_setup_script()
        .replace("{launch_code}", "fixture-launch-code")
        .replace("{listener}", "https://fixture-listener.invalid")
    )
    result = subprocess.run(
        ["bash", "-c", 'bash -c "$1" && echo "Claim attempted"', "bash", script],
        cwd=cwd,
        env=env,
        capture_output=True,
        text=True,
    )
    output = result.stdout + result.stderr
    assert "fixture-launch-code" not in output
    assert "fixture-listener" not in output
    assert "fixture-token" not in output
    return result


def _assert_setup_succeeded(result: subprocess.CompletedProcess[str]) -> None:
    assert result.returncode == 0, result.stderr + result.stdout
    assert result.stdout.splitlines()[-2:] == [
        "worker_setup: succeeded (status 0)",
        "Claim attempted",
    ]
    assert "worker_setup: completed worker-ready" in result.stdout
    assert "worker_setup: failed operation:" not in result.stderr


def _assert_setup_failed(
    result: subprocess.CompletedProcess[str], status: int, operation: str, stage: str
) -> None:
    assert result.returncode == status, result.stderr + result.stdout
    assert (
        f"worker_setup: failed operation: {operation} (status {status})"
        in result.stderr
    )
    assert f"worker_setup: last completed stage: {stage} (" in result.stderr
    assert "worker_setup: succeeded" not in result.stdout
    assert "Claim attempted" not in result.stdout
    assert "https://fixture-token@example.test/vellum" not in (
        result.stdout + result.stderr
    )


def _stub_worker_fetch(fixture: Fixture) -> None:
    git = fixture.shims / "git"
    real_git = git.resolve()
    git.unlink()
    executable(
        git,
        "#!/bin/sh\n"
        'if [ "$5" = fetch ] && [ "$8" = --dry-run ]; then\n'
        '  [ "$GIT_TERMINAL_PROMPT" = 0 ] || exit 2\n'
        '  case "${10}" in\n'
        '    +refs/heads/staging:*) [ -d "$IGNITE_CLOUD_DIR" ] || exit 2; ref=staging ;;\n'
        "    +refs/ignite/release:*) ref=release ;;\n"
        "    *) exit 2 ;;\n"
        "  esac\n"
        f'  echo "$ref" >> "{fixture.root / "worker-fetch.log"}"\n'
        '  if [ "${FAKE_FETCH_REFUSED:-}" = "$ref" ]; then\n'
        "    echo 'access denied to https://fixture-token@example.test/vellum' >&2\n"
        "    exit 128\n"
        "  fi\n"
        "fi\n"
        f'exec "{real_git}" "$@"\n',
    )


def _assert_staging_refused(
    result: subprocess.CompletedProcess[str], stage: str
) -> None:
    _assert_setup_failed(result, 128, "check-staging-access", stage)
    assert result.stderr.count("cannot fetch staging from origin") == 1
    assert "check Git access in the Codex Cloud runtime environment" in result.stderr
    assert "worker_setup: completed worker-ready" not in result.stdout


def _set_tree_writable(root: Path, *, writable: bool) -> None:
    if not root.exists():
        return
    entries = sorted(root.rglob("*"), key=lambda p: len(p.parts), reverse=True)
    entries.append(root)
    for path in entries:
        if path.is_symlink():
            continue
        mode = path.stat().st_mode
        if writable:
            path.chmod(mode | stat.S_IWUSR)
        else:
            path.chmod(mode & ~(stat.S_IWUSR | stat.S_IWGRP | stat.S_IWOTH))


@pytest.mark.parametrize("retry_setup", [False, True])
def test_worker_setup_recovers_from_incomplete_mount_using_published_source(
    fixture: Fixture, retry_setup: bool
) -> None:
    # Add the real setup_codex.sh to the fixture repo and push staging + release to a bare origin.
    setup_copy = fixture.repo / "tools/cloud/setup_codex.sh"
    setup_copy.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(SCRIPT, setup_copy)
    fixture.git("add", "tools/cloud/setup_codex.sh")
    fixture.git("commit", "-q", "-m", "add setup_codex.sh")
    staging_commit = fixture.git("rev-parse", "HEAD")

    origin = fixture.root / "origin.git"
    subprocess.run(["git", "init", "-q", "--bare", str(origin)], check=True)
    fixture.git("remote", "set-url", "origin", str(origin))
    fixture.git("push", "-q", "origin", "HEAD:refs/heads/master")
    fixture.git("push", "-q", "origin", "HEAD:refs/heads/staging")
    fixture.git("push", "-q", "origin", "HEAD:refs/ignite/release")
    fixture.git("fetch", "-q", "origin", "master:refs/remotes/origin/master")

    workspace = fixture.root / "workspace"
    published_state = workspace / ".vellum-codex"
    published_mount = workspace / "vellum"
    scratch = fixture.root / "scratch"
    scratch.mkdir()

    # Phase 1: published environment setup runs against a complete checkout and publishes source.git.
    published = fixture.run(
        VELLUM_CODEX_HOME=str(published_state),
        VELLUM_CLOUD_CARGO_ALIAS=str(scratch / "published-cargo-alias"),
    )
    assert published.returncode == 0, published.stderr + published.stdout
    published_source = published_state / "source.git"
    assert published_source.is_dir()
    assert not (published_source / "objects/info/alternates").exists()
    assert (
        f"VELLUM_CODEX_SOURCE='{published_source}'"
        in (published_state / "env.sh").read_text()
    )

    # Phase 2: runtime has an incomplete project mount (missing .git/HEAD and setup_codex.sh),
    # a read-only published checkout & environment, and a different writable scratch directory.
    (published_mount / ".git").mkdir(parents=True)
    before_published = snapshot(published_state)
    try:
        if not RUNS_AS_ROOT:
            _set_tree_writable(fixture.repo, writable=False)
            _set_tree_writable(workspace, writable=False)

        driver = "python3 tools/src/vellum_tools/efficiency_merge.py %O %A %B %P"
        global_config = scratch / "gitconfig"
        global_config.write_text(f'[merge "efficiency-changes"]\n\tdriver = {driver}\n')
        env = fixture.env(
            GIT_CONFIG_GLOBAL=str(global_config),
            VELLUM_CODEX_WORKSPACE=str(workspace),
            VELLUM_CODEX_SCRATCH=str(scratch),
            VELLUM_CODEX_PUBLISHED_ENV=str(published_state / "env.sh"),
            VELLUM_CLOUD_CARGO_ALIAS=str(scratch / "ignite-cloud-cargo-home"),
        )
        _stub_worker_fetch(fixture)
        if retry_setup:
            # Fail after Rust and just installed. Remove the just archive before
            # retrying to verify the worker reuses the tools it already installed.
            uv = next(fixture.mirror.glob("uv-*.tar.gz"))
            saved_uv = uv.read_bytes()
            uv.unlink()
            failed = _run_setup_before_claim(published_mount, env)
            assert "setup_codex: last completed stage: fetch-cargo" in failed.stderr
            _assert_setup_failed(
                failed, 1, "prepare-worker-environment", "scratch-checkout"
            )
            match = re.search(r"^Worker directory: (.+)$", failed.stdout, re.MULTILINE)
            assert match is not None, failed.stdout
            env["VELLUM_CODEX_RETRY_DIR"] = match.group(1)
            fetch_log = fixture.root / "worker-fetch.log"
            fetch_log.unlink()
            denied_release = _run_setup_before_claim(
                published_mount, {**env, "FAKE_FETCH_REFUSED": "release"}
            )
            _assert_setup_failed(
                denied_release, 128, "check-release-access", "scratch-checkout"
            )
            assert fetch_log.read_text().splitlines() == ["release"]
            assert (
                "cannot fetch refs/ignite/release from origin" in denied_release.stderr
            )
            assert "setup_codex:" not in denied_release.stdout
            uv.write_bytes(saved_uv)
            next(fixture.mirror.glob("just-*.tar.gz")).unlink()
            refused = _run_setup_before_claim(
                published_mount, {**env, "FAKE_FETCH_REFUSED": "staging"}
            )
            assert "setup_codex: completed environment-ready" in refused.stdout
            assert f"reusing image ignite {staging_commit}" in refused.stdout
            _assert_staging_refused(refused, "scratch-checkout")
        run = _run_setup_before_claim(published_mount, env)
        _assert_setup_succeeded(run)
        assert f"Worker source: {published_source}" in run.stdout
        if not retry_setup:
            assert f"reusing image ignite {staging_commit}" in run.stdout
        match = re.search(r"^Worker directory: (.+)$", run.stdout, re.MULTILINE)
        assert match is not None, run.stdout
        work = Path(match.group(1).strip())
        assert work.parent == scratch
        if retry_setup:
            assert work == Path(env["VELLUM_CODEX_RETRY_DIR"])
        installed = work / "setup/ignite/bin" / staging_commit / "ignite"
        assert installed.is_file() and not installed.is_symlink()

        checkout = work / "checkout"
        head = subprocess.run(
            ["git", "-C", str(checkout), "rev-parse", "--verify", "HEAD"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
        assert head == staging_commit
        assert (checkout / "tools/cloud/setup_codex.sh").is_file()
        local_driver = subprocess.run(
            ["git", "config", "--local", "--get", "merge.efficiency-changes.driver"],
            cwd=checkout,
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
        assert local_driver == driver
        assert os.access(work, os.W_OK)
        assert os.access(checkout, os.W_OK)
        assert os.access(checkout / ".git", os.W_OK)
        assert (work / "setup/env.sh").is_file()
        assert not (work / "setup/source.git").exists()

        # Verify sourcing the prepared env.sh works and exposes ignite.
        check_env = subprocess.run(
            ["bash", "-c", f"source '{work / 'setup/env.sh'}' && ignite"],
            cwd=checkout,
            env=env,
            capture_output=True,
            text=True,
        )
        assert check_env.returncode == 0, check_env.stderr + check_env.stdout
        assert check_env.stdout.strip() == "ignite"

        fetch = subprocess.run(
            [
                "bash",
                "-c",
                'source "$1" && GIT_TERMINAL_PROMPT=0 git fetch --no-tags origin staging'
                " && git rev-parse FETCH_HEAD",
                "bash",
                str(work / "setup/env.sh"),
            ],
            cwd=checkout,
            env=env,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
        )
        assert fetch.returncode == 0, fetch.stderr
        assert fetch.stdout.strip() == staging_commit

        # Managed files in the published environment remained untouched.
        assert snapshot(published_state) == before_published
    finally:
        _set_tree_writable(workspace, writable=True)
        _set_tree_writable(fixture.repo, writable=True)


def test_worker_setup_checks_staging_on_a_writable_published_checkout(
    fixture: Fixture,
) -> None:
    fixture.git("branch", "staging")
    published = fixture.run()
    assert published.returncode == 0, published.stderr + published.stdout
    _stub_worker_fetch(fixture)
    worker_env = fixture.state / "env.sh"
    env = fixture.env(VELLUM_CODEX_PUBLISHED_ENV=str(worker_env))

    refused = _run_setup_before_claim(
        fixture.repo, {**env, "FAKE_FETCH_REFUSED": "staging"}
    )
    _assert_staging_refused(refused, "none")

    fetch_log = fixture.root / "worker-fetch.log"
    assert fetch_log.read_text().splitlines() == ["staging"]
    fetch_log.unlink()
    release_refused = _run_setup_before_claim(
        fixture.repo, {**env, "FAKE_FETCH_REFUSED": "release"}
    )
    _assert_setup_failed(release_refused, 128, "check-release-access", "none")
    assert (
        release_refused.stderr.count("cannot fetch refs/ignite/release from origin")
        == 1
    )
    assert fetch_log.read_text().splitlines() == ["staging", "release"]

    fetch_log.unlink()

    # A published environment can fail with status 1 before either fetch runs.
    ignite_link = fixture.state / "bin/ignite"
    ignite_target = ignite_link.readlink()
    ignite_link.unlink()
    no_ignite = _run_setup_before_claim(fixture.repo, env)
    _assert_setup_failed(no_ignite, 1, "find-ignite", "none")
    assert "ignite is missing from the prepared worker environment" in no_ignite.stderr
    ignite_link.symlink_to(ignite_target)

    alias = Path(env["VELLUM_CLOUD_CARGO_ALIAS"])
    alias_target = alias.readlink()
    alias.unlink()
    alias.mkdir()
    bad_env = _run_setup_before_claim(fixture.repo, env)
    _assert_setup_failed(bad_env, 1, "source-worker-environment", "none")
    assert "already exists and is not a symlink" in bad_env.stderr
    alias.rmdir()
    alias.symlink_to(alias_target)
    assert not fetch_log.exists()

    ready = _run_setup_before_claim(fixture.repo, env)
    _assert_setup_succeeded(ready)
    assert fetch_log.read_text().splitlines() == ["staging", "release"]
    assert f"Worker checkout: {fixture.repo}" in ready.stdout
    assert f"Worker environment: {worker_env}" in ready.stdout

    # Fail the exit handler's write after the checkout has reported readiness.
    bash_env = fixture.root / "fail-success-report.sh"
    bash_env.write_text(
        "printf() {\n"
        '  case "$1" in\n'
        "    'worker_setup: succeeded '*) return 73 ;;\n"
        "  esac\n"
        '  builtin printf "$@"\n'
        "}\n"
    )
    failed_at_exit = _run_setup_before_claim(
        fixture.repo, {**env, "BASH_ENV": str(bash_env)}
    )
    assert "worker_setup: completed worker-ready" in failed_at_exit.stdout
    _assert_setup_failed(failed_at_exit, 73, "report-success", "worker-ready")


def test_worker_setup_reports_missing_input_when_no_verified_source_exists(
    fixture: Fixture,
) -> None:
    workspace = fixture.root / "workspace"
    published_state = workspace / ".vellum-codex"
    published_mount = workspace / "vellum"
    scratch = fixture.root / "scratch"
    (published_mount / ".git").mkdir(parents=True)
    published_state.mkdir(parents=True)
    (published_state / "env.sh").write_text("# published env without source.git\n")
    scratch.mkdir()

    env = fixture.env(
        VELLUM_CODEX_WORKSPACE=str(workspace),
        VELLUM_CODEX_SCRATCH=str(scratch),
        VELLUM_CODEX_PUBLISHED_ENV=str(published_state / "env.sh"),
        VELLUM_CLOUD_CARGO_ALIAS=str(scratch / "ignite-cloud-cargo-home"),
    )
    run = subprocess.run(
        ["bash", "-c", _worker_setup_script()],
        cwd=published_mount,
        env=env,
        capture_output=True,
        text=True,
    )
    assert run.returncode != 0
    assert "missing verified local Git source" in run.stderr
    assert "older published environment detected" in run.stderr
    assert "source.git" in run.stderr
    assert "tools/cloud/setup_codex.sh" in run.stderr
    assert "operator refresh required" in run.stderr
    assert list(scratch.iterdir()) == []


def test_worker_setup_uses_published_source_from_env_sh_when_relocated(
    fixture: Fixture,
) -> None:
    setup_copy = fixture.repo / "tools/cloud/setup_codex.sh"
    setup_copy.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(SCRIPT, setup_copy)
    fixture.git("add", "tools/cloud/setup_codex.sh")
    fixture.git("commit", "-q", "-m", "add setup_codex.sh")
    staging_commit = fixture.git("rev-parse", "HEAD")

    origin = fixture.root / "origin.git"
    subprocess.run(["git", "init", "-q", "--bare", str(origin)], check=True)
    fixture.git("remote", "set-url", "origin", str(origin))
    fixture.git("push", "-q", "origin", "HEAD:refs/heads/master")
    fixture.git("push", "-q", "origin", "HEAD:refs/heads/staging")
    fixture.git("push", "-q", "origin", "HEAD:refs/ignite/release")
    fixture.git("fetch", "-q", "origin", "master:refs/remotes/origin/master")

    workspace = fixture.root / "workspace"
    published_state = workspace / ".vellum-codex"
    relocated_state = fixture.root / "relocated-state"
    published_mount = workspace / "vellum"
    scratch = fixture.root / "scratch"
    scratch.mkdir()

    published = fixture.run(
        VELLUM_CODEX_HOME=str(relocated_state),
        VELLUM_CLOUD_CARGO_ALIAS=str(scratch / "published-cargo-alias"),
    )
    assert published.returncode == 0, published.stderr + published.stdout
    relocated_source = relocated_state / "source.git"
    assert relocated_source.is_dir()

    # Copy only env.sh to /workspace/.vellum-codex so source.git is not beside env.sh.
    published_state.mkdir(parents=True)
    shutil.copy2(relocated_state / "env.sh", published_state / "env.sh")
    (published_mount / ".git").mkdir(parents=True)

    try:
        if not RUNS_AS_ROOT:
            _set_tree_writable(fixture.repo, writable=False)
            _set_tree_writable(workspace, writable=False)
            _set_tree_writable(relocated_state, writable=False)

        env = fixture.env(
            VELLUM_CODEX_WORKSPACE=str(workspace),
            VELLUM_CODEX_SCRATCH=str(scratch),
            VELLUM_CODEX_PUBLISHED_ENV=str(published_state / "env.sh"),
            VELLUM_CLOUD_CARGO_ALIAS=str(scratch / "ignite-cloud-cargo-home"),
        )
        run = subprocess.run(
            ["bash", "-c", _worker_setup_script()],
            cwd=published_mount,
            env=env,
            capture_output=True,
            text=True,
        )
        assert run.returncode == 0, run.stderr + run.stdout
        assert f"Worker source: {relocated_source}" in run.stdout
        match = re.search(r"^Worker directory: (.+)$", run.stdout, re.MULTILINE)
        assert match is not None, run.stdout
        work = Path(match.group(1).strip())
        head = subprocess.run(
            ["git", "-C", str(work / "checkout"), "rev-parse", "--verify", "HEAD"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
        assert head == staging_commit
    finally:
        _set_tree_writable(relocated_state, writable=True)
        _set_tree_writable(workspace, writable=True)
        _set_tree_writable(fixture.repo, writable=True)


def test_worker_setup_diagnoses_invalid_published_source(
    fixture: Fixture,
) -> None:
    workspace = fixture.root / "workspace"
    published_state = workspace / ".vellum-codex"
    published_mount = workspace / "vellum"
    scratch = fixture.root / "scratch"
    (published_mount / ".git").mkdir(parents=True)
    published_source = published_state / "source.git"
    published_source.mkdir(parents=True)
    (published_source / "objects/info").mkdir(parents=True)
    (published_source / "objects/info/alternates").write_text("/nonexistent\n")
    (published_state / "env.sh").write_text(
        f"export VELLUM_CODEX_HOME='{published_state}'\n"
        f"export VELLUM_CODEX_SOURCE='{published_source}'\n"
    )
    scratch.mkdir()

    env = fixture.env(
        VELLUM_CODEX_WORKSPACE=str(workspace),
        VELLUM_CODEX_SCRATCH=str(scratch),
        VELLUM_CODEX_PUBLISHED_ENV=str(published_state / "env.sh"),
        VELLUM_CLOUD_CARGO_ALIAS=str(scratch / "ignite-cloud-cargo-home"),
    )
    run = subprocess.run(
        ["bash", "-c", _worker_setup_script()],
        cwd=published_mount,
        env=env,
        capture_output=True,
        text=True,
    )
    assert run.returncode != 0
    assert "published source failed verification" in run.stderr
    assert "objects/info/alternates" in run.stderr
    assert "operator refresh required" in run.stderr
    assert list(scratch.iterdir()) == []


def test_setup_codex_rebuilds_published_source_missing_setup_script(
    fixture: Fixture,
) -> None:
    setup_copy = fixture.repo / "tools/cloud/setup_codex.sh"
    setup_copy.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(SCRIPT, setup_copy)
    fixture.git("add", "tools/cloud/setup_codex.sh")
    fixture.git("commit", "-q", "-m", "add setup_codex.sh")
    head = fixture.git("rev-parse", "HEAD")

    first = fixture.run()
    assert first.returncode == 0, first.stderr + first.stdout
    dest = fixture.state / "source.git"
    assert dest.is_dir()

    # Simulate an older/incomplete bare mirror at the same HEAD and origin that lacks setup_codex.sh.
    shutil.rmtree(dest)
    empty_repo = fixture.root / "empty-source"
    empty_repo.mkdir()
    subprocess.run(["git", "init", "-q", "-b", "master", str(empty_repo)], check=True)
    (empty_repo / "README").write_text("empty\n")
    subprocess.run(
        [
            "git",
            "-C",
            str(empty_repo),
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "add",
            "README",
        ],
        check=True,
    )
    subprocess.run(
        [
            "git",
            "-C",
            str(empty_repo),
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            "no setup script",
        ],
        check=True,
    )
    subprocess.run(
        ["git", "-C", str(empty_repo), "remote", "add", "origin", str(fixture.repo)],
        check=True,
    )
    subprocess.run(
        ["git", "clone", "-q", "--bare", "--no-local", str(empty_repo), str(dest)],
        check=True,
    )
    subprocess.run(
        ["git", "-C", str(dest), "remote", "set-url", "origin", str(fixture.repo)],
        check=True,
    )
    assert (
        subprocess.run(
            [
                "git",
                "-C",
                str(dest),
                "cat-file",
                "-e",
                "HEAD:tools/cloud/setup_codex.sh",
            ],
            capture_output=True,
        ).returncode
        != 0
    )

    second = fixture.run()
    assert second.returncode == 0, second.stderr + second.stdout
    rebuilt_head = subprocess.run(
        ["git", "-C", str(dest), "rev-parse", "--verify", "HEAD"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()
    assert rebuilt_head == head
    assert (
        subprocess.run(
            [
                "git",
                "-C",
                str(dest),
                "cat-file",
                "-e",
                "HEAD:tools/cloud/setup_codex.sh",
            ],
            capture_output=True,
        ).returncode
        == 0
    )
