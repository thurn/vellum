"""`vl oracle-pack`: the built XMage and Forge as one archive that cloud workers download.

A cloud container cannot run `just oracle-setup` within its setup budget (the Maven builds take
many minutes), so a fleet machine builds the oracles once, packs them into
`oracles-<key>.tar.zst` and uploads that to the hub (`ignite artifact put`), and
`tools/cloud/setup.sh` downloads it. `<key>` is a short hash of each oracle's pinned commit and
Maven build arguments in `oracles.py`, which is what a build's stamp records
(`oracles.stamp`): the archive holds those builds and nothing else. The Java harnesses are not
in it, because each oracle run compiles them in the container. Until 2026-12-02 the key also
covered the harness files, which change several times a day, so the archive's name went stale
within hours of each upload and cloud workers ran without the oracles.

The archive must run with no network but the download. Each oracle run resolves XMage's test
classpath with `mvn dependency:build-classpath`, which needs `maven-dependency-plugin` and its
own dependencies. The archive of 2026-12-02 was built before that runner and lacked them, so a
container fetched them from Maven Central, and in Claude cloud containers that failed: every
oracle run ended without a report, and `just card ingest` filed each card under
`oracle:could not run`. Now `pack_here` resolves the classpath before packing, Maven runs
`--offline` in a cache unpacked from an archive (`offline`), and `pack_here` writes no archive
until `probe` passes on a copy unpacked from it. `PACK_FORMAT` is in the key, so that a change to
what the archive must hold gets a new name, and containers holding the old one fetch the new.

That archive still failed in Claude cloud containers with "No plugin found for prefix
'dependency'", although it holds `maven-dependency-plugin` 2.8. A bare `dependency:` goal makes
Maven pick the plugin's version itself: Maven 3.8.7 (Debian and Ubuntu's, which built the
archive) has 2.8 among its own defaults, but Maven 3.9 does not and looks the version up in
repository metadata, which no archive holds and an offline Maven cannot fetch. So every Maven
command here names the plugin and its version (`DEPENDENCY_PLUGIN`), and offline Maven also
ignores which repository each artifact came from (`OFFLINE`), so that a container whose Maven
settings name a mirror still finds them. An archive is installed (`install`) by unpacking it
beside the cache and probing it there, and only a passing probe moves it in and writes the
marker, so a broken or partial install never keeps one.

On macOS the archive is built inside the Lima VM (`just client vm`), so that anything native in
the build matches the container's Linux; on Linux it is built in place. Run as a script (`python3 oracle_pack.py key`), this
module needs only the standard library, which is how `setup.sh` computes the key.
"""

from __future__ import annotations

import argparse
import hashlib
import os
import re
import shlex
import shutil
import subprocess
import sys
import time
from collections.abc import Callable
from pathlib import Path

REPO: Path = Path(__file__).resolve().parents[3]
KEY_LENGTH: int = 12
# What the archive holds beyond the pinned builds. Raise it whenever that changes, so that the
# archive gets a new name. 2: the Maven plugins that resolving XMage's classpath needs offline.
PACK_FORMAT: int = 2
# The plugin that resolves XMage's test classpath, named in full so that Maven does not have to
# choose its version (see the module's comment). 2.8 is the version the archive holds: Maven
# 3.8.7, which builds it, chooses 2.8 for a bare `dependency:` goal.
DEPENDENCY_PLUGIN: str = "org.apache.maven.plugins:maven-dependency-plugin:2.8"
# Maven's options in an unpacked archive. Maven records beside each downloaded artifact the
# repository it came from (`_remote.repositories`), and by default uses it only in a build that
# can reach a repository of that id. The archive's artifacts name `central`, so a container
# whose `settings.xml` sets a mirror of every repository found none of them offline. Pointing
# the record at a file that does not exist makes Maven treat each as installed locally.
OFFLINE: tuple[str, ...] = (
    "--offline",
    "-Daether.enhancedLocalRepository.trackingFilename=.vellum-untracked",
)
# Maven's records of failed downloads, which the archive leaves out: they hold nothing an
# offline run uses.
PACK_EXCLUDES: tuple[str, ...] = ("*.lastUpdated", "resolver-status.properties")
# The archive's members, relative to the oracles' cache: the two builds, their stamps and the
# Maven repository. The caches an oracle run makes beside them (compiled harnesses, the XMage
# classpath, class-data archives) name this machine's absolute paths, so each machine makes its
# own.
MEMBERS: tuple[str, ...] = ("xmage", "forge", "m2", "xmage.built", "forge.built")
CHECKS: Path = Path("ignite/checks/oracle.toml")
ORACLES: Path = Path("tools/src/vellum_tools/oracles.py")
# What the VM needs of the checkout: the Python tools and the harnesses they build from.
VM_SOURCE: str = "$HOME/oracle-pack-source"
VM_CACHE: str = "$HOME/oracle-pack-cache"
VM_OUT: str = "$HOME/oracle-pack-out.tar.zst"
VM: str = "vellum3d-bench"
# The data files that `oracles.py` reads when it is imported.
DATA: tuple[str, ...] = (
    "data/oracle-exporter-gaps.json",
    "data/oracle-divergences.json",
    "data/oracle-unconfirmed.json",
)
APT_PACKAGES: str = "openjdk-21-jdk-headless maven zstd git"


def key(repo: Path = REPO) -> str:
    """A short hash of each oracle's pinned commit and build arguments, read from the text of
    `oracles.py` so that the standard library alone computes it."""
    text = (repo / ORACLES).read_text()
    pins = re.findall(r'commit="([0-9a-f]{40})"', text)
    builds = [" ".join(b.split()) for b in re.findall(r"build=\(([^)]*)\)", text)]
    parts = pins + builds + ([f"format {PACK_FORMAT}"] if PACK_FORMAT > 1 else [])
    return hashlib.sha256("\0".join(parts).encode()).hexdigest()[:KEY_LENGTH]


def offline(cache: Path, repo: Path = REPO) -> bool:
    """Whether `cache` holds this key's archive, installed by `install`, which writes the
    marker `.oracles-<key>` only once the unpacked archive passes `probe`. Maven then runs offline: the
    archive holds every artifact an oracle run needs, and a container may have no route to
    Maven Central (Maven does not read `HTTPS_PROXY`). A pin change makes a new key, whose
    marker is absent, so `just oracle-setup` builds online."""
    return (cache / f".oracles-{key(repo)}").is_file()


def maven_options(cache: Path) -> list[str]:
    """The options of every oracle Maven command: batch mode, no transfer progress, the
    cache's own repository, and offline in an unpacked archive (`offline`)."""
    flags = ["-B", "--no-transfer-progress", f"-Dmaven.repo.local={cache / 'm2'}"]
    return flags + (list(OFFLINE) if offline(cache) else [])


def classpath_goal(out: Path) -> list[str]:
    """The arguments that write XMage's test classpath to `out`, from XMage's checkout: what
    each oracle run (`oracle_runner.xmage_classpath`) and `probe` run."""
    return [
        "-pl",
        "Mage.Tests",
        f"{DEPENDENCY_PLUGIN}:build-classpath",
        "-DincludeScope=test",
        f"-Dmdep.outputFile={out}",
    ]


def java_home() -> Path | None:
    """`JAVA_HOME`, else the newest Debian JDK 21: `oracle_linux.linux_jdk`, repeated because a
    script run of this module imports nothing of the package."""
    configured = os.environ.get("JAVA_HOME")
    if configured and Path(configured).is_dir():
        return Path(configured)
    homes = sorted(Path("/usr/lib/jvm").glob("java-21-openjdk-*"))
    return homes[-1] if homes else None


def probe(cache: Path, repo: Path = REPO) -> str | None:
    """Why the oracles unpacked in `cache` cannot run on this machine, or None when they can.

    It checks what an oracle run needs from the machine and the archive: both builds at the
    pins, Forge's jar, a JDK with `javac` (each run compiles the harnesses) and `mvn`, and that
    Maven resolves XMage's test classpath offline from the archive's repository, as each run
    does. `tools/cloud/setup.sh` runs it, so a container that cannot run the oracles says so
    at setup instead of in every oracle run."""
    pins = set(re.findall(r'commit="([0-9a-f]{40})"', (repo / ORACLES).read_text()))
    for name in ("xmage", "forge"):
        stamp = cache / f"{name}.built"
        words = stamp.read_text().split() if stamp.is_file() else []
        if not words or words[0] not in pins:
            return f"{stamp} does not name a pinned commit"
    target = cache / "forge" / "forge-gui-desktop" / "target"
    if not any(target.glob("forge-gui-desktop-*-jar-with-dependencies.jar")):
        return f"no Forge desktop jar in {target}"
    home = java_home()
    if home is None or not (home / "bin" / "javac").is_file():
        return (
            "no JDK 21 with javac: set JAVA_HOME or apt install openjdk-21-jdk-headless"
        )
    maven = shutil.which("mvn")
    if maven is None:
        return "no mvn on PATH: apt install maven"
    out = cache / ".probe-classpath"
    command = [maven, "-q", "-B", *OFFLINE, f"-Dmaven.repo.local={cache / 'm2'}"]
    command += classpath_goal(out)
    try:
        done = subprocess.run(
            command,
            cwd=cache / "xmage",
            env={**os.environ, "JAVA_HOME": str(home)},
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            timeout=300,
            check=False,
        )
    except (OSError, subprocess.TimeoutExpired) as e:
        return f"Maven could not resolve XMage's test classpath: {e}"
    resolved = out.is_file()
    out.unlink(missing_ok=True)
    if done.returncode != 0 or not resolved:
        said = [ln for ln in (done.stdout + done.stderr).splitlines() if "ERROR" in ln]
        first = said[0] if said else f"exit {done.returncode}"
        return f"Maven could not resolve XMage's test classpath offline: {first}"
    return None


def archive_name(repo: Path = REPO) -> str:
    return f"oracles-{key(repo)}.tar.zst"


def artifacts_url(repo: Path = REPO) -> str | None:
    """The hub's public artifacts address, `<[hub] public_url>/<[hub] project>/api/artifacts`
    from `ignite.toml`, or None when either setting is missing."""
    import tomllib

    try:
        hub = tomllib.loads((repo / "ignite.toml").read_text()).get("hub", {})
    except (OSError, tomllib.TOMLDecodeError):
        return None
    url, project = hub.get("public_url"), hub.get("project")
    if not url or not project:
        return None
    return f"{url.rstrip('/')}/{project}/api/artifacts"


def fetch_prebuilt(dest: Path, repo: Path = REPO, url: str | None = None) -> bool:
    """On Linux, downloads this key's archive from the hub and unpacks it into `dest`, the
    oracles' cache folder. Returns whether it did; False off Linux (the archive is a Linux
    build), without an artifacts address, or when the hub has no archive for the key.

    `tools/cloud/setup.sh` downloads the archive too, but within the container's setup budget,
    which the `ignite` build can use up, so a container could start without the oracles. This
    runs when an oracle check finds them missing, with no budget but the download's own.
    """
    if not sys.platform.startswith("linux"):
        return False
    url = url or artifacts_url(repo)
    if url is None:
        return False
    name = archive_name(repo)
    dest.mkdir(parents=True, exist_ok=True)
    part = dest / f".{name}.part"
    print(f"oracles: fetching {name} from the hub", file=sys.stderr, flush=True)
    started = time.monotonic()
    try:
        got = subprocess.run(
            ["curl", "-fsSL", "--retry", "2", "-o", str(part), f"{url}/{name}"],
            check=False,
            timeout=1200,
        )
        if got.returncode != 0:
            print(f"oracles: the hub has no {name}", file=sys.stderr)
            return False
        why = install(part, dest, repo)
    except (OSError, subprocess.TimeoutExpired) as e:
        why = f"fetching {name} failed: {e}"
    finally:
        part.unlink(missing_ok=True)
    if why is not None:
        print(f"oracles: {why}", file=sys.stderr)
        return False
    print(
        f"oracles: unpacked {name} in {time.monotonic() - started:.0f} s",
        file=sys.stderr,
    )
    return True


def install(archive: Path, cache: Path, repo: Path = REPO) -> str | None:
    """Installs `archive` in `cache`: unpacks it into a folder beside the cache, runs `probe`
    there, and only when that passes moves its members into the cache and writes the marker
    `.oracles-<key>`. Returns why it did not, or None.

    A run cut off part way (a timeout, a full disk) leaves the cache as it was and no marker,
    so the next run installs again instead of trusting a partial copy. The caller holds the
    cache's `fetch.lock`."""
    marker = cache / f".oracles-{key(repo)}"
    marker.unlink(missing_ok=True)
    staging = cache / ".unpack"
    shutil.rmtree(staging, ignore_errors=True)
    staging.mkdir(parents=True)
    try:
        unpack = ["tar", "--use-compress-program", "zstd -d", "-xf", str(archive)]
        done = subprocess.run([*unpack, "-C", str(staging)], check=False, timeout=600)
        if done.returncode != 0:
            return f"{archive.name} does not unpack"
        why = probe(staging, repo)
        if why is not None:
            return why
        for entry in staging.iterdir():
            old = cache / entry.name
            if old.is_dir() and not old.is_symlink():
                shutil.rmtree(old)
            else:
                old.unlink(missing_ok=True)
            entry.rename(old)
        marker.touch()
        return None
    finally:
        shutil.rmtree(staging, ignore_errors=True)


def checked(cache: Path, repo: Path = REPO) -> str | None:
    """Whether the archive installed in `cache` still runs: None when its marker is there and
    `probe` passes; otherwise why not, after removing the marker so that nothing runs Maven
    offline in a cache that cannot, and the next setup installs the archive again."""
    marker = cache / f".oracles-{key(repo)}"
    if not marker.is_file():
        return f"no {marker.name} in {cache}"
    why = probe(cache, repo)
    if why is not None:
        marker.unlink(missing_ok=True)
    return why


def cloud_provision(repo: Path = REPO) -> None:
    """In a cloud container on Linux, installs the system packages and the oracles with
    `tools/cloud/setup.sh oracles`, or waits for the run that the session-start hook started in
    the background. Setup skips the packages too when its time runs out, and the archive cannot
    run without the JDK and Maven among them. Elsewhere it does nothing."""
    from . import system

    if not (sys.platform.startswith("linux") and system.in_cloud()):
        return
    print("oracles: waiting for this container's oracle setup", file=sys.stderr)
    subprocess.run(
        ["bash", str(repo / "tools" / "cloud" / "setup.sh"), "oracles"],
        stdout=sys.stderr,
        check=False,
    )


def fetch_missing(dest: Path, ready: Callable[[], bool]) -> None:
    """[`cloud_provision`] and then [`fetch_prebuilt`] into `dest` unless `ready()` says the
    oracles are built, so that a cloud container whose setup ran out of time gets them when an
    oracle check needs them. The setup script takes the lock below itself, so it runs before
    this function does. That lock is not `oracles.locked()`, which some callers already hold,
    and `ready()` is asked again once it is held."""
    from . import system

    cloud_provision()
    with system.file_lock(dest / "fetch.lock", None):
        if not ready():
            fetch_prebuilt(dest)


def pack_here(out: Path) -> int:
    """Packs this machine's built oracles (`MEMBERS`) into `out`, after resolving XMage's test
    classpath so that the repository holds the plugins that needs. Unpacks the archive into a
    scratch folder and runs `probe` there, offline; deletes the archive and fails if it fails.
    """
    from . import oracle_runner, oracles

    oracles.require_built()
    root = oracles.root()
    if offline(root):
        # Packing an unpacked archive again would only copy it, and the offline Maven commands
        # could not add a missing plugin.
        print("oracle-pack: this cache was unpacked from an archive", file=sys.stderr)
        return 1
    started = time.monotonic()
    xmage = oracles.XMAGE
    # The cached classpath may predate this machine's repository, so resolve it again.
    (root / "xmage-test.cp.stamp").unlink(missing_ok=True)
    try:
        oracle_runner.xmage_classpath(
            oracles.checkout(xmage),
            oracles.stamp(xmage),
            root,
            oracles.mvn,
            oracles.java_home(),
            oracles.log_dir() / "oracle-pack.log",
        )
    except RuntimeError as e:
        print(f"oracle-pack: {e}", file=sys.stderr)
        return 1
    command = ["tar", "--use-compress-program", "zstd -T0 -10", "-cf", str(out)]
    command += [f"--exclude={pattern}" for pattern in PACK_EXCLUDES]
    code = subprocess.run([*command, "-C", str(root), *MEMBERS], check=False).returncode
    if code != 0:
        return code
    size = out.stat().st_size / 2**20
    print(f"oracle-pack: {out} {size:.0f} MiB in {time.monotonic() - started:.0f} s")
    why = probe_archive(out)
    if why is not None:
        out.unlink(missing_ok=True)
        print(f"oracle-pack: the archive fails its probe: {why}", file=sys.stderr)
        return 1
    print("oracle-pack: the unpacked archive passes its offline probe")
    return 0


def published(clone: Path, have: Callable[[str], bool]) -> bool:
    """Whether the hub has `clone`'s archive, by `have`, or `clone` has no oracles to pack."""
    return not (clone / ORACLES).is_file() or have(archive_name(clone))


def publish_missing(
    clone: Path,
    have: Callable[[str], bool],
    run: Callable[[list[str]], int],
    upload: Callable[[str, Path], None],
) -> None:
    """Builds and uploads `clone`'s `oracles-<key>.tar.zst` when the hub lacks it. The fleet's
    cloud pack producer (`cloud_pack.py`) calls it on each round, so that a change to a pin, a
    build argument or `PACK_FORMAT` gets its archive within a round instead of leaving cloud
    workers without the oracles until someone runs `vl oracle-pack` by hand. `run` runs a
    command and returns its exit code; `upload` puts a file on the hub under a name. The build
    is this machine's `just oracle-setup`, so its own oracles move to `clone`'s pins too.
    """
    if published(clone, have):
        return
    name = archive_name(clone)
    out = clone.parent / name
    try:
        # As in the VM: the clone's own tools, on the standard library alone.
        source = f"PYTHONPATH={clone / 'tools' / 'src'}"
        code = run(
            [
                "env",
                source,
                "python3",
                "-m",
                "vellum_tools.oracle_pack",
                "build",
                str(out),
            ]
        )
        if code == 0:
            upload(name, out)
        else:
            print(f"oracle-pack: building {name} failed ({code})", file=sys.stderr)
    finally:
        out.unlink(missing_ok=True)


def probe_archive(archive: Path) -> str | None:
    """`install` of `archive` into a scratch folder beside it, as a container installs it."""
    import tempfile

    with tempfile.TemporaryDirectory(prefix="oracle-pack-", dir=archive.parent) as tmp:
        return install(archive, Path(tmp))


def build_and_pack(out: Path) -> int:
    """On Linux: `oracle-setup`, then the archive."""
    from . import oracles

    code = oracles.setup(argparse.Namespace())
    return code if code != 0 else pack_here(out)


def pack_in_vm(out: Path) -> int:
    """Sends this checkout's tools to the VM, builds and packs there, and copies the archive
    out. The VM mounts only the main checkout, so a worktree's files go in over stdin.
    """
    from . import bench

    code = bench.vm_ensure(VM, 8, 12)
    if code != 0:
        return code
    sent = subprocess.run(
        ["tar", "-cf", "-", "tools/src", "tools/oracles", str(CHECKS), *DATA],
        cwd=REPO,
        env={**os.environ, "COPYFILE_DISABLE": "1"},
        stdout=subprocess.PIPE,
        check=True,
    ).stdout
    script = f"""set -e
if ! dpkg -s {APT_PACKAGES} >/dev/null 2>&1; then
  sudo apt-get update -qq
  sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq {APT_PACKAGES}
fi
rm -rf {VM_SOURCE}; mkdir -p {VM_SOURCE} {VM_CACHE}
tar -xf - -C {VM_SOURCE}
cd {VM_SOURCE}
VELLUM_CACHE={VM_CACHE} PYTHONPATH=tools/src python3 -m vellum_tools.oracle_pack build {VM_OUT}
"""
    command = bench.vm_command(script, VM, "/")
    code = subprocess.run(command, input=sent, check=False).returncode
    if code != 0:
        return code
    home = subprocess.run(
        bench.vm_command("echo $HOME", VM, "/"), capture_output=True, text=True
    ).stdout.strip()
    return subprocess.run(
        ["limactl", "copy", f"{VM}:{home}/{Path(VM_OUT).name}", str(out)], check=False
    ).returncode


def pack(_args: argparse.Namespace) -> int:
    """Writes `oracles-<key>.tar.zst` in the current directory, ready for `ignite artifact
    put`, and prints the command."""
    out = Path.cwd() / archive_name()
    if sys.platform.startswith("linux"):
        code = build_and_pack(out)
    else:
        code = pack_in_vm(out)
    if code == 0:
        print(f"upload with: ignite artifact put {shlex.quote(str(out))}")
    return code


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = sub.add_parser(
        "oracle-pack",
        help="build the oracles in the Linux VM and pack them as oracles-<key>.tar.zst",
    )
    p.set_defaults(func=pack)


if __name__ == "__main__":
    # For tools/cloud/setup.sh: `key` prints the archive's name's key, `check <cache>` probes an
    # installed archive (`checked`), and `install <archive> <cache>` installs one under the
    # cache's `fetch.lock`, the lock `fetch_missing` holds. `probe <cache>` probes a cache as
    # it is. `build <file>` builds the oracles here and packs them (what the VM runs).
    if sys.argv[1:2] == ["key"]:
        print(key())
    elif sys.argv[1:2] == ["probe"] and len(sys.argv) == 3:
        sys.exit(probe(Path(sys.argv[2])))
    elif sys.argv[1:2] == ["check"] and len(sys.argv) == 3:
        sys.exit(checked(Path(sys.argv[2])))
    elif sys.argv[1:2] == ["install"] and len(sys.argv) == 4:
        import fcntl

        target = Path(sys.argv[3])
        target.mkdir(parents=True, exist_ok=True)
        with open(target / "fetch.lock", "w") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            sys.exit(install(Path(sys.argv[2]), target))
    elif sys.argv[1:2] == ["build"]:
        sys.exit(build_and_pack(Path(sys.argv[2])))
    else:
        sys.exit(
            "usage: oracle_pack.py key | probe <cache> | check <cache>"
            " | install <archive> <cache> | build <file>"
        )
