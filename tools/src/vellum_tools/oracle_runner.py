"""Cached Java compilation and direct JUnit execution for the Forge and XMage oracles.

`compile_forge_harness` caches `VellumForgeHarness.class` by a stamp of its source, the Forge jar
and `JAVA_HOME`, avoiding a ~3.7 CPU-second `javac` invocation on every Forge check.

`run_xmage_tests` bypasses Maven on every XMage check: it caches `Mage.Tests`'s test classpath
per XMage pin and caches the compiled base classes (`VellumScenarioTest` and `VellumXmageRunner`),
then compiles only the generated `*VellumTest.java` files with `javac` and runs them directly via
`java` in `VellumXmageRunner`. Both `javac` and `java` receive their classpath and sources through
JDK `@argfile` files so Windows command-line limits are never hit.
"""

from __future__ import annotations

import hashlib
import json
import os
import shlex
import shutil
import subprocess
import tempfile
import threading
import xml.etree.ElementTree as ET
import zipfile
from collections.abc import Callable, Iterator, Sequence
from contextlib import contextmanager
from pathlib import Path
from typing import cast
from urllib.parse import unquote, urlsplit

from . import oracle_pack, paths, xmage_java

_FORGE_HARNESS_SRC: Path = paths.TOOLS / "oracles" / "VellumForgeHarness.java"

XMAGE_RUNNER_SRC: Path = paths.TOOLS / "oracles" / "VellumXmageRunner.java"
SNAPSHOT_MATCHER_SRC: Path = paths.TOOLS / "oracles" / "SnapshotMatcher.java"
XMAGE_RUNNER_CLASS = f"{xmage_java.PACKAGE}.VellumXmageRunner"


def test_class(export: xmage_java.Export, separate: bool) -> str:
    """A separate class keeps its compiled code when a retry omits sibling methods."""
    name = xmage_java.class_name(export.card)
    if separate:
        number = export.method.partition("_")[0]
        return f"{name}_{number}"
    return name


def write_xmage_tests(
    exports: Sequence[xmage_java.Export], directory: Path, separate: bool = False
) -> list[str]:
    """Writes the base class and the test classes for the supported scenarios into
    `directory`, which it empties first. Returns the class names.

    This lives here, with the code that runs the tests, rather than in `xmage_java` with the
    rendering: the oracle check family hashes the rendered class into each check's digest, so
    `xmage_java` is only a digest input, while this module is one of the family's inputs
    (`RUN_MODULES` in `vellum_tools/ignite/oracle.py`)."""
    directory.mkdir(parents=True, exist_ok=True)
    for old in directory.glob("*.java"):
        old.unlink()
    base = xmage_java.BASE
    (directory / base.name).write_text(base.read_text(), newline="\n")
    by_class: dict[str, list[xmage_java.Export]] = {}
    for export in exports:
        if export.unsupported is None:
            by_class.setdefault(test_class(export, separate), []).append(export)
    classes = []
    for name, group in by_class.items():
        text = xmage_java.render_class(group[0].card, group, name=name)
        (directory / f"{name}.java").write_text(text, newline="\n")
        classes.append(name)
    return classes


# Options for every JVM this module starts (`java` and `javac`). Each JVM lives for seconds, and
# the default collector, JIT compilers and thread pools start worker threads that burn several
# times the wall time in CPU (a 12 s XMage run used 39 CPU-s) and would oversubscribe a core grant
# when XMage and Forge overlap. Bounding each JVM to one active processor with the serial
# collector and first-tier compiler keeps each engine within a one-core process budget.
ENGINE_CORE_BUDGET: dict[str, int] = {"xmage": 1, "forge": 1}
# Held while a run brings the shared harness classes, jars and class path up to date, so that the
# chunks an adapter plays at once in threads (`vellum_tools/ignite/oracle.py`) build them once.
_SETUP = threading.Lock()
JVM_FLAGS = (
    "-XX:+UseSerialGC",
    "-XX:TieredStopAtLevel=1",
    "-XX:ActiveProcessorCount=1",
    "-Xshare:auto",
)


# Each engine's own pin-independent Java files: an edit to one changes only that engine's side hash.
ENGINE_SIDES: dict[str, tuple[str, ...]] = {
    "xmage": (
        "tools/oracles/SnapshotMatcher.java",
        "tools/oracles/VellumXmageRunner.java",
        "tools/src/vellum_tools/VellumScenarioTest.java",
    ),
    "forge": ("tools/oracles/VellumForgeHarness.java",),
}


def side_hash(repo: Path, engine: str, pin: str) -> str:
    """A hash of one engine's side: its pinned commit and its Java harness files in `repo`."""
    digest = hashlib.sha256(pin.encode())
    for path in sorted(repo / name for name in ENGINE_SIDES[engine]):
        if not path.is_file():
            continue
        digest.update(path.relative_to(repo).as_posix().encode() + b"\0")
        digest.update(path.read_bytes())
    return digest.hexdigest()


def cds_archive(root: Path, engine: str, side: str) -> Path:
    """The class-data sharing archive of one engine and side, `<root>/cds/<engine>-<side>.jsa`."""
    return root / "cds" / f"{engine}-{side}.jsa"


def cds_flags(archive: Path, harness: Path | None = None) -> tuple[str, ...]:
    """Use a shared archive for this engine and build of its harness jar.
    The JVM writes the archive at exit if missing and the class path holds only jars."""
    # HotSpot rejects an archive after its harness jar is replaced, even with identical
    # bytes. AutoCreateSharedArchive can leave that rejected archive in place forever.
    if harness is not None:
        stat = harness.stat()
        key = hashlib.sha256(
            f"{archive.stem}:{stat.st_size}:{stat.st_mtime_ns}".encode()
        )
        engine = archive.stem.partition("-")[0]
        archive = archive.with_name(f"{engine}-{key.hexdigest()}.jsa")
    archive.parent.mkdir(parents=True, exist_ok=True)
    return ("-XX:+AutoCreateSharedArchive", f"-XX:SharedArchiveFile={archive}")


def _jar_directory(directory: Path, jar: Path) -> None:
    """Writes the files under `directory` into `jar` in a fixed order, replacing it atomically."""
    temporary = jar.with_name(f"{jar.name}.{os.getpid()}.tmp")
    with zipfile.ZipFile(temporary, "w", zipfile.ZIP_STORED) as archive:
        for path in sorted(p for p in directory.rglob("*") if p.is_file()):
            entry = zipfile.ZipInfo(path.relative_to(directory).as_posix())
            entry.compress_type = zipfile.ZIP_STORED
            archive.writestr(entry, path.read_bytes())
    temporary.replace(jar)


def _jars(classpath: str, root: Path, stamp: str) -> list[str]:
    """`classpath` with each directory that holds files replaced by a jar of them, kept in
    `root` for the XMage build `stamp`, and every other directory left out. XMage's own build
    leaves its test classes in `Mage.Tests/target`, which the oracles a cloud container unpacks
    still hold. The JVM refuses to write its archive (`cds_flags`) with such a directory on the
    class path, but only after replaying the run to prepare it: every batch paid for that.
    """
    parts: list[str] = []
    for part in classpath.split(os.pathsep):
        directory = Path(part)
        if not directory.is_dir():
            parts.append(part)
        elif any(p.is_file() for p in directory.rglob("*")):
            name = hashlib.sha256(f"{stamp} {part}".encode()).hexdigest()[:16]
            jar = root / f"xmage-{directory.name}-{name}.jar"
            if not jar.is_file():
                _jar_directory(directory, jar)
            parts.append(str(jar))
    return parts


def _argfile_quote(value: str) -> str:
    """Quotes one token for a JDK `@argfile` (supports spaces and backslashes on Windows)."""
    escaped = value.replace("\\", "\\\\").replace('"', '\\"')
    return f'"{escaped}"'


def _write_argfile(path: Path, args: Sequence[str]) -> None:
    path.write_text("\n".join(_argfile_quote(a) for a in args) + "\n", encoding="utf-8")


def _forge_harness_stamp(java_home: Path, jar: Path, harness: Path) -> str:
    jar_stat = jar.stat()
    payload = "\0".join(
        (
            hashlib.sha256(harness.read_bytes()).hexdigest(),
            str(jar.resolve()),
            str(jar_stat.st_size),
            str(jar_stat.st_mtime_ns),
            str(java_home),
        )
    )
    return hashlib.sha256(payload.encode()).hexdigest()


class HarnessCompileError(RuntimeError):
    """A Java harness file that this repository owns (`VellumScenarioTest.java`,
    `VellumXmageRunner.java`, `VellumForgeHarness.java`) does not compile. Unlike a machine
    that lacks the oracles, this is a fault of the tree being checked, so the adapter reports
    it as a failure with the compiler's first errors in the message."""

    def __init__(self, engine: str, output: str) -> None:
        lines = [line for line in output.splitlines() if line.strip()]
        errors = [line for line in lines if "error:" in line] or lines
        self.engine = engine
        self.errors: str = "\n".join(errors[:6])
        super().__init__(f"the {engine} harness does not compile:\n{self.errors}")


class HarnessCrash(RuntimeError):
    """The harness process exited with an error before it could write results."""


def compile_forge_harness(java_home: Path, jar: Path, harness: Path, out: Path) -> None:
    """Compiles `VellumForgeHarness.java` into `out` when its source, jar or JDK changed."""
    out.mkdir(parents=True, exist_ok=True)
    stamp_file = out / ".stamp"
    compiled = out / "vellum" / "VellumForgeHarness.class"
    expected = _forge_harness_stamp(java_home, jar, harness)
    if (
        compiled.is_file()
        and out.with_suffix(".jar").is_file()
        and stamp_file.is_file()
        and stamp_file.read_text().strip() == expected
    ):
        return
    done = subprocess.run(
        [
            str(java_home / "bin" / "javac"),
            "-nowarn",
            "-encoding",
            "UTF-8",
            "-d",
            str(out),
            "-cp",
            str(jar),
            str(harness),
        ],
        check=False,
        capture_output=True,
        text=True,
    )
    if done.returncode != 0:
        raise HarnessCompileError("forge", done.stdout + done.stderr)
    # The harness runs from a jar so that the class path holds no directory (see `cds_flags`).
    _jar_directory(out, out.with_suffix(".jar"))
    stamp_file.write_text(expected + "\n")


def run_forge_harness(
    java_home: Path,
    jar: Path,
    classes: Path,
    cwd: Path,
    scenarios: Path,
    results: Path,
    log: Path,
    archive: Path,
) -> list[dict[str, object]]:
    """Play exported scenarios in Forge and return one result per scenario. `archive` is the
    class-data sharing archive of this Forge side (`cds_archive`)."""
    with _SETUP:
        compile_forge_harness(java_home, jar, _FORGE_HARNESS_SRC, classes)
    # A retry uses the same work directory. Only this invocation can supply verdicts.
    results.unlink(missing_ok=True)
    with log.open("w") as f:
        code = subprocess.run(
            [
                str(java_home / "bin" / "java"),
                *JVM_FLAGS,
                *cds_flags(archive, classes.with_suffix(".jar")),
                "-Djava.awt.headless=true",
                "-cp",
                os.pathsep.join([str(jar), str(classes.with_suffix(".jar"))]),
                "vellum.VellumForgeHarness",
                str(scenarios),
                str(results),
            ],
            cwd=cwd,
            stdin=subprocess.DEVNULL,
            stdout=f,
            stderr=subprocess.STDOUT,
            check=False,
        ).returncode
    if code != 0:
        tail = "\n".join(log.read_text().splitlines()[-30:])
        raise HarnessCrash(f"the Forge harness exited {code}; see {log}\n{tail}")
    if not results.is_file():
        raise RuntimeError(f"the Forge harness wrote no results; see {log}")
    return cast(list[dict[str, object]], json.loads(results.read_text()))


def _maven_settings(path: Path) -> ET.Element:
    return ET.parse(path).getroot() if path.is_file() else ET.Element("settings")


def _active_maven_proxy(settings: ET.Element) -> bool:
    return any(
        proxy.findtext("{*}active", "true").strip().lower() == "true"
        for proxy in settings.findall("{*}proxies/{*}proxy")
    )


def _maven_bypass() -> str:
    entries = (os.environ.get("no_proxy") or os.environ.get("NO_PROXY", "")).split(",")
    hosts = []
    for entry in entries:
        host = entry.strip().lstrip(".")
        if host and ":" not in host and "/" not in host:
            hosts.append(host)
            if "*" not in host:
                hosts.append(f"*.{host}")
    return "|".join(hosts)


@contextmanager
def maven_egress(
    argv: Sequence[str], cwd: Path | None
) -> Iterator[tuple[list[str], dict[str, str]]]:
    """Supply Codex Cloud egress to Maven without changing the user's settings files."""
    cmd = list(argv)
    env = dict(os.environ)
    trust_store = env.get("VELLUM_CODEX_MAVEN_TRUST_STORE")
    proxy_url = env.get("https_proxy") or env.get("HTTPS_PROXY")
    if not trust_store or not proxy_url or Path(cmd[0]).name != "mvn":
        yield cmd, env
        return

    proxy = urlsplit(proxy_url if "://" in proxy_url else f"http://{proxy_url}")
    if proxy.scheme not in {"http", "https"} or not proxy.hostname:
        raise ValueError("Invalid Codex Cloud HTTPS proxy URL")
    if Path(trust_store).is_file() and not any(
        "-Djavax.net.ssl.trustStore=" in env.get(name, "")
        for name in (
            "JAVA_TOOL_OPTIONS",
            "JDK_JAVA_OPTIONS",
            "MAVEN_OPTS",
            "_JAVA_OPTIONS",
        )
    ):
        env["JDK_JAVA_OPTIONS"] = (
            f'{env.get("JDK_JAVA_OPTIONS", "")} -Djavax.net.ssl.trustStore="{trust_store}"'
        ).strip()

    # Explicit settings may carry routing and credentials of their own.
    config = (cwd or Path.cwd()) / ".mvn" / "maven.config"
    options = shlex.split(env.get("MAVEN_ARGS", "")) + cmd[1:]
    if config.is_file():
        options += config.read_text(encoding="utf-8").splitlines()
    if any(
        option.strip().split("=", 1)[0]
        in {"-s", "--settings", "-gs", "--global-settings"}
        or option.lstrip().startswith(
            ("-s ", "--settings ", "-gs ", "--global-settings ")
        )
        for option in options
    ):
        yield cmd, env
        return

    user_settings = env.get("VELLUM_CODEX_MAVEN_USER_SETTINGS")
    settings = _maven_settings(
        Path(user_settings) if user_settings else Path.home() / ".m2" / "settings.xml"
    )
    executable = shutil.which(cmd[0])
    if executable:
        global_settings = (
            Path(executable).resolve().parent.parent / "conf" / "settings.xml"
        )
        if _active_maven_proxy(_maven_settings(global_settings)):
            yield cmd, env
            return
    if _active_maven_proxy(settings):
        yield cmd, env
        return

    namespace = settings.tag.rpartition("}")[0] + "}" if "}" in settings.tag else ""
    proxies = settings.find(f"{namespace}proxies")
    if proxies is None:
        proxies = ET.SubElement(settings, f"{namespace}proxies")
    node = ET.SubElement(proxies, f"{namespace}proxy")
    fields = {
        "id": "vellum-codex-egress",
        "active": "true",
        "protocol": proxy.scheme,
        "host": proxy.hostname,
        "port": str(proxy.port or (443 if proxy.scheme == "https" else 80)),
        "nonProxyHosts": _maven_bypass(),
    }
    for field, credential in (
        ("username", proxy.username),
        ("password", proxy.password),
    ):
        if credential is not None:
            name = f"VELLUM_MAVEN_PROXY_{field.upper()}"
            env[name] = unquote(credential)
            fields[field] = "${env." + name + "}"
    for field, value in fields.items():
        ET.SubElement(node, namespace + field).text = value
    with tempfile.TemporaryDirectory(prefix="vellum-maven-") as tmp:
        path = Path(tmp) / "settings.xml"
        ET.ElementTree(settings).write(path, encoding="utf-8", xml_declaration=True)
        yield [cmd[0], "--settings", str(path), *cmd[1:]], env


# Maven arguments that build XMage's test module and install its reactor jars into `<root>/m2`.
XMAGE_INSTALL_ARGS: tuple[str, ...] = (
    "-pl",
    "Mage.Tests",
    "-am",
    "install",
    "-DskipTests",
)


def _run_xmage_mvn(
    cmd: list[str], xmage: Path, java_home: Path, log: Path
) -> subprocess.CompletedProcess[bytes]:
    with maven_egress(cmd, xmage) as (cmd, env), log.open("a", encoding="utf-8") as f:
        f.write(f"$ {' '.join(cmd)}\n")
        f.flush()
        return subprocess.run(
            cmd,
            cwd=xmage,
            env={**env, "JAVA_HOME": str(java_home)},
            stdin=subprocess.DEVNULL,
            stdout=f,
            stderr=subprocess.STDOUT,
            check=False,
        )


def _missing_local_xmage(log: Path, offset: int) -> bool:
    if not log.is_file():
        return False
    with log.open("r", encoding="utf-8", errors="replace") as f:
        f.seek(offset)
        output = f.read()
    return "org.mage:" in output and "Could not resolve dependencies" in output


def _clear_xmage_last_updated(root: Path) -> None:
    mage_repo = root / "m2" / "org" / "mage"
    if not mage_repo.is_dir():
        return
    for marker in mage_repo.rglob("*.lastUpdated"):
        marker.unlink(missing_ok=True)


def xmage_classpath(
    xmage: Path,
    xmage_stamp: str,
    root: Path,
    mvn_argv: Callable[..., list[str]],
    java_home: Path,
    log: Path,
) -> str:
    """The test classpath of `Mage.Tests`, cached in `root` under `xmage_stamp`.

    The classpath holds absolute paths under `xmage` and `root`, so the stamp names them too: a
    cache directory that moved, as when the project was renamed, resolves the classpath again
    instead of handing `javac` paths that no longer exist."""
    cp_file = root / "xmage-test.cp"
    stamp_file = root / "xmage-test.cp.stamp"
    stamp = f"{xmage_stamp} {xmage} {root}"
    if (
        cp_file.is_file()
        and stamp_file.is_file()
        and stamp_file.read_text().strip() == stamp
    ):
        cached = cp_file.read_text(encoding="utf-8").strip()
        # The classpath names absolute paths, so it is stale when the cache has moved (the
        # project's rename moved it from ~/.cache/beryl) even though XMage has not changed.
        # javac then failed to find any XMage class, and no XMage check reported a result.
        # The `Mage.Tests/target` directories exist only after a Maven build, which this runner
        # never does, so they are not checked: requiring them made every run resolve the
        # classpath again with `mvn` (about 10 CPU-seconds).
        unbuilt = {
            str(xmage / "Mage.Tests" / "target" / "test-classes"),
            str(xmage / "Mage.Tests" / "target" / "classes"),
        }
        if all(
            Path(part).exists()
            for part in cached.split(os.pathsep)
            if part not in unbuilt
        ):
            return cached

    raw_cp = root / "xmage-test.cp.raw"
    # The goal names the plugin's version, as `oracle_pack.probe` does, so that an unpacked
    # archive resolves it offline whichever Maven the machine has.
    cmd = mvn_argv(*oracle_pack.classpath_goal(raw_cp), "-q")
    log_offset = log.stat().st_size if log.is_file() else 0
    done = _run_xmage_mvn(cmd, xmage, java_home, log)
    if (done.returncode != 0 or not raw_cp.is_file()) and _missing_local_xmage(
        log, log_offset
    ):
        # If `<root>/m2` was wiped or evicted while `xmage/` stayed intact, `build-classpath`
        # cannot fetch local `org.mage:*` reactor artifacts from remote repositories and leaves
        # `.lastUpdated` negative-cache markers behind. Reinstall them once and retry.
        _clear_xmage_last_updated(root)
        installed = _run_xmage_mvn(mvn_argv(*XMAGE_INSTALL_ARGS), xmage, java_home, log)
        if installed.returncode == 0:
            done = _run_xmage_mvn(cmd, xmage, java_home, log)
    if done.returncode != 0 or not raw_cp.is_file():
        raise RuntimeError(
            f"failed to resolve Mage.Tests test classpath (exit {done.returncode}); see {log}"
        )
    deps = raw_cp.read_text(encoding="utf-8").strip()
    raw_cp.unlink(missing_ok=True)
    parts = [
        str(xmage / "Mage.Tests" / "target" / "test-classes"),
        str(xmage / "Mage.Tests" / "target" / "classes"),
    ]
    if deps:
        parts.append(deps)
    cp = os.pathsep.join(parts)
    cp_file.write_text(cp + "\n", encoding="utf-8")
    stamp_file.write_text(stamp + "\n", encoding="utf-8")
    return cp


def _xmage_base_stamp(xmage_stamp: str, java_home: Path, classpath: str) -> str:
    # As for the Forge jar, a replacement at the same path invalidates compiled code.
    inputs = [
        java_home / "release",
        *(Path(p) for p in classpath.split(os.pathsep) if p),
    ]
    versions = []
    for path in inputs:
        if path.is_file():
            stat = path.stat()
            versions.append(f"{path}:{stat.st_size}:{stat.st_mtime_ns}")
    payload = "\0".join(
        (
            xmage_stamp,
            str(java_home),
            classpath,
            *versions,
            hashlib.sha256(xmage_java.BASE.read_bytes()).hexdigest(),
            hashlib.sha256(XMAGE_RUNNER_SRC.read_bytes()).hexdigest(),
            hashlib.sha256(SNAPSHOT_MATCHER_SRC.read_bytes()).hexdigest(),
        )
    )
    return hashlib.sha256(payload.encode()).hexdigest()


def compile_xmage_base(
    java_home: Path, classpath: str, xmage_stamp: str, out: Path, log: Path
) -> str:
    """Compiles `VellumScenarioTest.java`, `VellumXmageRunner.java` and `SnapshotMatcher.java`
    into `out` when changed. Returns the stamp for tests compiled against them."""
    out.mkdir(parents=True, exist_ok=True)
    stamp_file = out / ".stamp"
    base_cls = out / "org" / "mage" / "test" / "vellum" / "VellumScenarioTest.class"
    runner_cls = out / "org" / "mage" / "test" / "vellum" / "VellumXmageRunner.class"
    expected = _xmage_base_stamp(xmage_stamp, java_home, classpath)
    if (
        base_cls.is_file()
        and runner_cls.is_file()
        and out.with_suffix(".jar").is_file()
        and stamp_file.is_file()
        and stamp_file.read_text().strip() == expected
    ):
        return expected

    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="vellum-xmage-base-") as tmp:
        argfile = Path(tmp) / "javac.args"
        _write_argfile(
            argfile,
            [
                "-proc:none",
                "-nowarn",
                "-encoding",
                "UTF-8",
                "-cp",
                classpath,
                "-d",
                str(out),
                str(xmage_java.BASE),
                str(XMAGE_RUNNER_SRC),
                str(SNAPSHOT_MATCHER_SRC),
            ],
        )
        cmd = [str(java_home / "bin" / "javac"), f"@{argfile}"]
        with log.open("a", encoding="utf-8") as f:
            f.write(f"$ {' '.join(cmd)} (base classes)\n")
            f.flush()
            offset = f.tell()
            done = subprocess.run(
                cmd,
                stdin=subprocess.DEVNULL,
                stdout=f,
                stderr=subprocess.STDOUT,
                check=False,
            )
    if done.returncode != 0:
        with log.open(encoding="utf-8") as f:
            f.seek(offset)
            raise HarnessCompileError("xmage", f.read())
    # The runs load the base classes from a jar so that the class path holds no directory.
    _jar_directory(out, out.with_suffix(".jar"))
    stamp_file.write_text(expected + "\n", encoding="utf-8")
    return expected


def class_cache_key(source: Path, side: str) -> str:
    """Hash the generated source with the XMage side and its compilation inputs."""
    return hashlib.sha256(source.read_bytes() + b"\0" + side.encode()).hexdigest()


def _compile_missing_classes(
    java_home: Path,
    compile_cp: str,
    sources: Sequence[Path],
    cache: Path,
    keys: dict[Path, str],
    log: Path,
) -> bool:
    """Compiles `sources` in one `javac` run and files the classes of each source (its own class
    and the classes nested in it) under `cache/<key>/`. Returns whether it compiled."""
    with tempfile.TemporaryDirectory(prefix="vellum-xmage-run-") as tmp:
        tmp_path = Path(tmp)
        out_dir = tmp_path / "classes"
        out_dir.mkdir()
        javac_args = tmp_path / "javac.args"
        _write_argfile(
            javac_args,
            [
                "-proc:none",
                "-nowarn",
                "-encoding",
                "UTF-8",
                "-cp",
                compile_cp,
                "-d",
                str(out_dir),
                *(str(p) for p in sources),
            ],
        )
        javac_cmd = [
            str(java_home / "bin" / "javac"),
            *(f"-J{flag}" for flag in JVM_FLAGS),
            f"@{javac_args}",
        ]
        with log.open("a", encoding="utf-8") as f:
            f.write(f"$ {' '.join(javac_cmd)} ({len(sources)} test classes)\n")
            f.flush()
            compiled = subprocess.run(
                javac_cmd,
                stdin=subprocess.DEVNULL,
                stdout=f,
                stderr=subprocess.STDOUT,
                check=False,
            )
        if compiled.returncode != 0:
            return False
        package = out_dir.joinpath(*xmage_java.PACKAGE.split("."))
        for source in sources:
            target = cache / keys[source]
            staging = cache / f"{keys[source]}.{os.getpid()}.tmp"
            shutil.rmtree(staging, ignore_errors=True)
            shutil.copytree(
                package,
                staging.joinpath(*xmage_java.PACKAGE.split(".")),
                ignore=_other_classes(source.stem),
            )
            try:
                staging.replace(target)
            except OSError:
                # A concurrent run filed the same class first; its copy is identical.
                shutil.rmtree(staging, ignore_errors=True)
    return True


def _other_classes(name: str) -> Callable[[str, list[str]], list[str]]:
    """A `copytree` filter that keeps `<name>.class` and `<name>$*.class` only."""

    def ignore(_: str, files: list[str]) -> list[str]:
        return [
            f for f in files if f != f"{name}.class" and not f.startswith(f"{name}$")
        ]

    return ignore


def run_xmage_tests(
    java_home: Path,
    xmage: Path,
    xmage_stamp: str,
    root: Path,
    mvn_argv: Callable[..., list[str]],
    src_dir: Path,
    classes: Sequence[str],
    log: Path,
    side: str,
    *,
    classify_failures: bool = False,
) -> dict[tuple[str, str], str | None]:
    """Compiles the generated `*VellumTest.java` files in `src_dir` and runs them in XMage via
    `VellumXmageRunner`. Returns `(class_name, method_name) -> None | failure_message`.

    A compiled class is kept under `<root>/xmage-classes/<class_cache_key>/`, so a scenario whose
    source is unchanged is not compiled again. The run's class path holds only jars, so that its
    class-data sharing archive (`cds_archive`, one per XMage `side`) can be made; the runner
    loads the test classes from the cached directories.
    """
    if not classes:
        return {}
    base_dir = root / "xmage-bases" / side
    with _SETUP:
        cp = xmage_classpath(xmage, xmage_stamp, root, mvn_argv, java_home, log)
        base_stamp = compile_xmage_base(java_home, cp, xmage_stamp, base_dir, log)
        jars = _jars(cp, root, xmage_stamp)

    test_sources = sorted(
        p for p in src_dir.glob("*.java") if p.name != xmage_java.BASE.name
    )
    if not test_sources:
        return {}

    cache = root / "xmage-classes"
    cache.mkdir(parents=True, exist_ok=True)
    keys = {p: class_cache_key(p, f"{side}:{base_stamp}") for p in test_sources}
    missing = [p for p in test_sources if not (cache / keys[p]).is_dir()]
    if missing and not _compile_missing_classes(
        java_home, os.pathsep.join([str(base_dir), cp]), missing, cache, keys, log
    ):
        return {}

    with tempfile.TemporaryDirectory(prefix="vellum-xmage-run-") as tmp:
        tmp_path = Path(tmp)
        classes_file = tmp_path / "classes.txt"
        classes_file.write_text(
            "\n".join(f"{xmage_java.PACKAGE}.{c}" for c in classes) + "\n",
            encoding="utf-8",
        )
        results_file = tmp_path / "results.json"
        class_roots = [cache / keys[p] for p in test_sources]
        run_cp = os.pathsep.join([str(base_dir.with_suffix(".jar")), *jars])
        java_args = tmp_path / "java.args"
        _write_argfile(
            java_args,
            [
                *JVM_FLAGS,
                *cds_flags(
                    cds_archive(root, "xmage", f"{side}-{base_stamp}"),
                    base_dir.with_suffix(".jar"),
                ),
                "-Dxmage.dataCollectors.printGameLogs=false",
                *(["-Dvellum.classifyFailures=true"] if classify_failures else []),
                "-cp",
                run_cp,
                XMAGE_RUNNER_CLASS,
                str(results_file),
                str(classes_file),
                str(base_dir),
                *(str(r) for r in class_roots),
            ],
        )
        java_cmd = [str(java_home / "bin" / "java"), f"@{java_args}"]
        with log.open("a", encoding="utf-8") as f:
            f.write(f"$ {' '.join(java_cmd)}\n")
            f.flush()
            process = subprocess.run(
                java_cmd,
                cwd=xmage / "Mage.Tests",
                stdin=subprocess.DEVNULL,
                stdout=f,
                stderr=subprocess.STDOUT,
                check=False,
            )
        if not results_file.is_file():
            if classify_failures and process.returncode != 0:
                raise HarnessCrash(
                    f"the XMage harness exited {process.returncode}; see {log}"
                )
            return {}
        raw = cast(
            dict[str, str | None], json.loads(results_file.read_text(encoding="utf-8"))
        )
    outcomes: dict[tuple[str, str], str | None] = {}
    for key, message in raw.items():
        cls, _, method = key.partition(".")
        if cls and method:
            outcomes[(cls, method)] = message
    return outcomes
