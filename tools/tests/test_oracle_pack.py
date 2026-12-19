import subprocess
import sys
from collections.abc import Callable
from pathlib import Path

import pytest

from vellum_tools import oracle_pack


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
