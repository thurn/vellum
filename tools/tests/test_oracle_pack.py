import os
import subprocess
import sys
from collections.abc import Callable
from pathlib import Path

import pytest

from vellum_tools import oracle_pack, oracle_runner


def make_repo(root: Path, pin: str, build: str, harness: str) -> Path:
    (root / "tools/oracles").mkdir(parents=True)
    (root / "tools/src/vellum_tools").mkdir(parents=True)
    (root / oracle_pack.ORACLES).write_text(
        f'X = Oracle(\n    commit="{pin * 40}",\n    build=({build}),\n)\n'
    )
    (root / "tools/oracles/H.java").write_text(harness)
    return root


def test_key_follows_pins_and_build_arguments_but_not_harnesses(tmp_path: Path) -> None:
    build = '"-pl", "Mage.Tests", "install"'
    a = oracle_pack.key(make_repo(tmp_path / "a", "a", build, "class H {}"))
    assert len(a) == oracle_pack.KEY_LENGTH
    # Each oracle run compiles the harnesses, so the archive does not change with them.
    assert a == oracle_pack.key(
        make_repo(tmp_path / "b", "a", build, "class H { int x; }")
    )
    assert a != oracle_pack.key(make_repo(tmp_path / "c", "b", build, "class H {}"))
    other = '"-pl", "Mage.Tests", "-am", "install"'
    assert a != oracle_pack.key(make_repo(tmp_path / "d", "a", other, "class H {}"))


def test_the_key_reads_the_real_pins() -> None:
    assert len(oracle_pack.key()) == oracle_pack.KEY_LENGTH


def test_the_artifacts_address_comes_from_the_hub_settings(tmp_path: Path) -> None:
    (tmp_path / "ignite.toml").write_text(
        '[hub]\nurl = "http://x"\nproject = "by"\npublic_url = "https://h.example/"\n'
    )
    assert oracle_pack.artifacts_url(tmp_path) == "https://h.example/by/api/artifacts"
    (tmp_path / "ignite.toml").write_text('[hub]\nproject = "by"\n')
    assert oracle_pack.artifacts_url(tmp_path) is None


def test_a_linux_machine_unpacks_the_archive_for_its_key(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo = make_repo(tmp_path / "repo", "a", '"-q"', "class H {}")
    built = tmp_path / "built"
    (built / "xmage").mkdir(parents=True)
    (built / "xmage.built").write_text("stamp\n")
    served = tmp_path / "served"
    served.mkdir()
    archive = served / oracle_pack.archive_name(repo)
    subprocess.run(
        [
            "tar",
            "--use-compress-program",
            "zstd",
            "-cf",
            str(archive),
            "-C",
            str(built),
            ".",
        ],
        check=True,
    )
    cache = tmp_path / "cache"
    # The fake archive has no Forge and no Maven, so its probe is stood in for.
    monkeypatch.setattr(oracle_pack, "probe", lambda _cache, _repo: None)
    monkeypatch.setattr(sys, "platform", "darwin")
    assert not oracle_pack.fetch_prebuilt(cache, repo, f"file://{served}")
    monkeypatch.setattr(sys, "platform", "linux")
    assert oracle_pack.fetch_prebuilt(cache, repo, f"file://{served}")
    assert (cache / "xmage.built").read_text() == "stamp\n"
    assert (cache / f".oracles-{oracle_pack.key(repo)}").is_file()
    assert not list(cache.glob(".*.part"))
    archive.unlink()
    assert not oracle_pack.fetch_prebuilt(tmp_path / "empty", repo, f"file://{served}")


def test_a_new_pack_format_renames_the_archive(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo = make_repo(tmp_path, "a", '"install"', "class H {}")
    before = oracle_pack.key(repo)
    monkeypatch.setattr(oracle_pack, "PACK_FORMAT", oracle_pack.PACK_FORMAT + 1)
    assert oracle_pack.key(repo) != before


def test_maven_runs_offline_only_in_an_unpacked_archive(tmp_path: Path) -> None:
    repo = make_repo(tmp_path / "repo", "a", '"install"', "class H {}")
    cache = tmp_path / "cache"
    cache.mkdir()
    assert "--offline" not in oracle_pack.maven_options(cache)
    assert not oracle_pack.offline(cache, repo)
    (cache / f".oracles-{oracle_pack.key(repo)}").touch()
    assert oracle_pack.offline(cache, repo)
    # A pin change makes a new key, so `just oracle-setup` builds online again.
    other = make_repo(tmp_path / "other", "b", '"install"', "class H {}")
    assert not oracle_pack.offline(cache, other)


def test_the_probe_names_a_build_at_another_pin(tmp_path: Path) -> None:
    repo = make_repo(tmp_path / "repo", "a", '"install"', "class H {}")
    cache = tmp_path / "cache"
    cache.mkdir()
    (cache / "xmage.built").write_text(f"{'a' * 40} install\n")
    (cache / "forge.built").write_text(f"{'c' * 40} install\n")
    why = oracle_pack.probe(cache, repo)
    assert why is not None and "forge.built" in why


def test_publish_builds_and_uploads_only_a_missing_archive(tmp_path: Path) -> None:
    repo = make_repo(tmp_path / "clone", "a", '"install"', "class H {}")
    name = oracle_pack.archive_name(repo)
    uploads: list[tuple[str, bool]] = []
    commands: list[list[str]] = []

    def build(code: int) -> Callable[[list[str]], int]:
        def run(command: list[str]) -> int:
            commands.append(command)
            Path(command[-1]).write_text("archive")
            return code

        return run

    def upload(n: str, f: Path) -> None:
        uploads.append((n, f.is_file()))

    oracle_pack.publish_missing(repo, lambda n: n == name, build(0), upload)
    assert commands == [] and uploads == []
    oracle_pack.publish_missing(repo, lambda _: False, build(1), upload)
    assert uploads == []
    oracle_pack.publish_missing(repo, lambda _: False, build(0), upload)
    assert uploads == [(name, True)]
    assert "vellum_tools.oracle_pack" in commands[-1]
    # The archive is gone once uploaded or failed.
    assert not (repo.parent / name).exists()


def fake_oracles(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> tuple[Path, Path]:
    """A repository and an unpacked archive whose `probe` can pass: stamps at the pins, a
    Forge jar, a JDK with `javac`, and an `mvn` that behaves as Maven 3.9 does offline. It
    writes the classpath only for the plugin named with its version, run with every offline
    option, and only while the archive's repository holds the file `m2/ok`."""
    repo = make_repo(tmp_path / "repo", "a", '"install"', "class H {}")
    archive = tmp_path / "archive"
    archive.mkdir()
    for name in ("xmage", "forge"):
        (archive / f"{name}.built").write_text(f"{'a' * 40} install\n")
    jar = archive / "forge/forge-gui-desktop/target"
    jar.mkdir(parents=True)
    (jar / "forge-gui-desktop-1-jar-with-dependencies.jar").write_text("")
    (archive / "xmage").mkdir()
    (archive / "m2").mkdir()
    (archive / "m2/ok").write_text("")
    jdk = tmp_path / "jdk"
    (jdk / "bin").mkdir(parents=True)
    (jdk / "bin/javac").write_text("")
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    required = " ".join(
        [*oracle_pack.OFFLINE, f"{oracle_pack.DEPENDENCY_PLUGIN}:build-classpath"]
    )
    mvn = bin_dir / "mvn"
    mvn.write_text(
        "#!/bin/sh\n"
        'out=; repo=; args=" $* "\n'
        'for a in "$@"; do case "$a" in -Dmdep.outputFile=*) out=${a#*=} ;; '
        "-Dmaven.repo.local=*) repo=${a#*=} ;; esac; done\n"
        f'for want in {required}; do case "$args" in *" $want "*) ;; '
        "*) echo \"[ERROR] No plugin found for prefix 'dependency'\"; exit 1 ;; esac; done\n"
        '[ -f "$repo/ok" ] || { echo "[ERROR] missing artifact"; exit 1; }\n'
        'echo "/m2/dep.jar" > "$out"\n'
    )
    mvn.chmod(0o755)
    monkeypatch.setenv("PATH", f"{bin_dir}:{os.environ['PATH']}")
    monkeypatch.setenv("JAVA_HOME", str(jdk))
    return repo, archive


def pack(archive: Path, out: Path) -> Path:
    command = ["tar", "--use-compress-program", "zstd", "-cf", str(out)]
    subprocess.run([*command, "-C", str(archive), "."], check=True)
    return out


def test_the_probe_and_every_oracle_run_name_the_plugins_version(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Maven 3.9 cannot choose `maven-dependency-plugin`'s version offline, so a bare
    `dependency:` goal failed in containers: the probe and the runner pass the same goal.
    """
    repo, archive = fake_oracles(tmp_path, monkeypatch)
    assert oracle_pack.probe(archive, repo) is None
    (archive / f".oracles-{oracle_pack.key()}").touch()
    log = tmp_path / "run.log"
    cp = oracle_runner.xmage_classpath(
        archive / "xmage",
        "stamp",
        archive,
        lambda *a: ["mvn", *oracle_pack.maven_options(archive), *a],
        tmp_path / "jdk",
        log,
    )
    assert cp.endswith("/m2/dep.jar"), log.read_text()
    (archive / "m2/ok").unlink()
    why = oracle_pack.probe(archive, repo)
    assert why is not None and "missing artifact" in why


def test_an_install_keeps_its_marker_only_when_its_probe_passes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo, archive = fake_oracles(tmp_path, monkeypatch)
    cache = tmp_path / "cache"
    marker = cache / f".oracles-{oracle_pack.key(repo)}"
    # A partial install from a run cut off part way, with a marker left by an older setup.
    (cache / "xmage").mkdir(parents=True)
    (cache / "xmage/stale").write_text("")
    marker.touch()
    (archive / "m2/ok").unlink()
    broken = pack(archive, tmp_path / "broken.tar.zst")
    why = oracle_pack.install(broken, cache, repo)
    assert why is not None and "missing artifact" in why
    assert not marker.exists() and (cache / "xmage/stale").exists()
    assert not (cache / ".unpack").exists()
    (archive / "m2/ok").write_text("")
    assert (
        oracle_pack.install(pack(archive, tmp_path / "good.tar.zst"), cache, repo)
        is None
    )
    assert marker.is_file() and not (cache / "xmage/stale").exists()
    assert oracle_pack.checked(cache, repo) is None
    # A cache that breaks later loses its marker, so the next setup installs again and no
    # oracle run trusts it offline.
    (cache / "m2/ok").unlink()
    assert oracle_pack.checked(cache, repo) is not None
    assert not marker.exists()
    assert oracle_pack.checked(cache, repo) is not None


def test_the_archive_leaves_out_failed_download_records() -> None:
    assert "*.lastUpdated" in oracle_pack.PACK_EXCLUDES


def test_fetch_prebuilt_rejects_failing_probe_without_marker_and_retries_cleanly(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A simulated probe failure during on-demand fetch leaves no false success marker and
    cleans staging files; retrying once the served archive is healthy installs and passes.
    """
    from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
    import threading

    repo, archive = fake_oracles(tmp_path, monkeypatch)
    serve_dir = tmp_path / "serve"
    serve_dir.mkdir()
    name = oracle_pack.archive_name(repo)
    (archive / "m2/ok").unlink()
    pack(archive, serve_dir / name)

    class QuietHandler(SimpleHTTPRequestHandler):
        def __init__(self, *args: object, **kwargs: object) -> None:
            super().__init__(*args, directory=str(serve_dir), **kwargs)  # type: ignore[arg-type]

        def log_message(self, *args: object) -> None:
            pass

    server = ThreadingHTTPServer(("127.0.0.1", 0), QuietHandler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        monkeypatch.setattr(oracle_pack.sys, "platform", "linux")
        url = f"http://127.0.0.1:{server.server_address[1]}"
        cache = tmp_path / "cache"
        assert not oracle_pack.fetch_prebuilt(cache, repo=repo, url=url)
        marker = cache / f".oracles-{oracle_pack.key(repo)}"
        assert not marker.exists()
        assert not (cache / ".unpack").exists()
        assert not list(cache.glob(".*.part"))
        # Repair the served archive and retry.
        (archive / "m2/ok").write_text("")
        pack(archive, serve_dir / name)
        assert oracle_pack.fetch_prebuilt(cache, repo=repo, url=url)
        assert marker.is_file()
        assert oracle_pack.checked(cache, repo) is None
    finally:
        server.shutdown()
        server.server_close()


def test_checked_drops_marker_when_mvn_is_missing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """If `system packages` was skipped or `mvn` is gone, `checked` reports the missing tool
    and removes the stale marker rather than yielding a false pass."""
    repo, archive = fake_oracles(tmp_path, monkeypatch)
    cache = tmp_path / "cache"
    assert (
        oracle_pack.install(pack(archive, tmp_path / "ok.tar.zst"), cache, repo) is None
    )
    marker = cache / f".oracles-{oracle_pack.key(repo)}"
    assert marker.is_file()
    monkeypatch.setattr(oracle_pack.shutil, "which", lambda _cmd: None)
    why = oracle_pack.checked(cache, repo)
    assert why is not None and "no mvn on PATH" in why
    assert not marker.exists()
