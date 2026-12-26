"""A relative count's builds, with the real count script and Cargo on a small workspace."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

from vellum_tools import bench, count_gate, count_relative, source_mirror

GATE = count_gate.Gate("lucca_counts::decide::*", 0, 1.0)


def git(repo: Path, *args: str) -> None:
    subprocess.run(["git", "-C", str(repo), *args], capture_output=True, check=True)


# The benchmark of the small workspace below. A constant compiled into `altered` and a data file
# found through the package's own path make up its count, so that a crate or a file left over
# from the other checkout would change the verdict.
SMALL_BENCH = """
fn main() {
    let name = std::env::args().last().unwrap();
    if env!("CARGO_CRATE_NAME") == "lucca_steps" {
        println!(r#"{{"pairing": "deck-a--deck-a", "steps": 10}}"#);
        return;
    }
    let corpus = concat!(env!("CARGO_MANIFEST_DIR"), "/corpus");
    let read: u64 = std::fs::read_to_string(corpus).unwrap().trim().parse().unwrap();
    let count = gungraun::BASE + altered::COST + read;
    let (module, id) = name.rsplit_once("::").unwrap();
    println!(r#"{{"module_path": "{module}", "id": "{id}", "profiles": [{{"tool": "Callgrind", "data": {{"total": {{"metrics": {{"Ir": {{"values": {{"new": {count}}}}}}}}}}}}}]}}"#);
}
"""


def small_workspace(repo: Path) -> None:
    """A committed Cargo workspace with the count gate's benchmarks and two dependencies."""
    benches = {"lucca_counts", count_gate.champion_counts.STEPS_BENCH}
    benches.update(name.split("::")[0] for name in count_gate.TRACKED.values())
    targets = "".join(
        f'[[bench]]\nname = "{name}"\npath = "count.rs"\nharness = false\n'
        for name in sorted(benches)
    )
    files = {
        "Cargo.toml": '[workspace]\nmembers = ["engine/crates/*"]\nresolver = "3"\n',
        "rust-toolchain.toml": (bench.paths.REPO / "rust-toolchain.toml").read_text(),
        str(count_gate.GATE_FILE): (
            f'benchmark = "{GATE.benchmark}"\ntolerance_percent = 1.0\n'
        ),
        "engine/crates/vellum_bench/Cargo.toml": (
            '[package]\nname = "vellum_bench"\nversion = "0.0.0"\nedition = "2024"\n'
            '[dev-dependencies]\ngungraun = { path = "../gungraun" }\n'
            'altered = { path = "../altered" }\n' + targets
        ),
        "engine/crates/vellum_bench/src/lib.rs": "",
        "engine/crates/vellum_bench/count.rs": SMALL_BENCH,
        "engine/crates/vellum_bench/corpus": "7",
    }
    for name, source in (
        ("gungraun", "pub const BASE: u64 = 1_000_000;"),
        ("altered", "pub const COST: u64 = 0;"),
    ):
        files[f"engine/crates/{name}/Cargo.toml"] = (
            f'[package]\nname = "{name}"\nversion = "0.20.0"\nedition = "2024"\n'
        )
        files[f"engine/crates/{name}/src/lib.rs"] = source
    for name, text in files.items():
        path = repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    subprocess.run(
        ["cargo", "generate-lockfile", "--offline"], cwd=repo, check=True, timeout=60
    )
    git(repo, "init", "-q")
    git(repo, "add", ".")
    git(repo, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "base")


@pytest.mark.skipif(
    sys.platform != "linux" or shutil.which("cargo") is None,
    reason="builds in the native count shell",
)
def test_relative_counts_rebuild_only_what_differs(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Runs the real script and Cargo on a workspace in which one of two dependencies differs."""
    monkeypatch.setattr(bench.vm_host, "NATIVE", True)
    repo = tmp_path / "repo"
    small_workspace(repo)
    compiled = tmp_path / "compiled"
    wrapper = tmp_path / "rustc-wrapper"
    wrapper.write_text(
        '#!/bin/sh\nfor word; do [ "$last" = --crate-name ] &&'
        f' echo "$word" >>{compiled}; last=$word; done\nexec "$@"\n'
    )
    wrapper.chmod(0o755)
    home = Path.home()
    monkeypatch.setenv("CARGO_HOME", os.environ.get("CARGO_HOME", str(home / ".cargo")))
    monkeypatch.setenv(
        "RUSTUP_HOME", os.environ.get("RUSTUP_HOME", str(home / ".rustup"))
    )
    monkeypatch.setenv("HOME", str(tmp_path))
    monkeypatch.setenv("RUSTC_WRAPPER", str(wrapper))
    monkeypatch.setenv("IGNITE_CORES", "1")
    monkeypatch.setattr(bench.paths, "REPO", repo)
    monkeypatch.setattr(bench.paths, "worktree_names", lambda: [])
    monkeypatch.setattr(bench, "provision_script", lambda *_: "")
    crates = repo / "engine/crates"

    def compare() -> tuple[int, str, list[str]]:
        """The exit code, the verdict, and the dependencies compiled."""
        compiled.write_text("")
        code = count_relative.relative_gate("HEAD")
        said = capsys.readouterr().err
        verdict = next(line for line in said.splitlines() if " before," in line)
        built = compiled.read_text().split()
        return code, verdict, [c for c in built if c in ("gungraun", "altered")]

    (crates / "altered/src/lib.rs").write_text("pub const COST: u64 = 5_000;")
    (crates / "vellum_bench/corpus").write_text("8")
    code, verdict, built = compare()
    assert code == 0
    assert "1,000,007 instructions before, 1,005,008 after" in verdict
    # The base builds both dependencies, and this checkout only the one that differs.
    assert sorted(built) == ["altered", "altered", "gungraun"]

    # The next attempt reuses the unchanged dependency on both sides.
    (crates / "altered/src/lib.rs").write_text("pub const COST: u64 = 20_000;")
    code, verdict, built = compare()
    assert code == 1
    assert "1,000,007 instructions before, 1,020,008 after" in verdict
    assert "over the 1.0% tolerance" in verdict
    assert built == ["altered", "altered"]


def test_a_mirror_touches_only_what_differs(tmp_path: Path) -> None:
    incoming, source = tmp_path / "incoming", tmp_path / "source"
    for root in (incoming, source):
        (root / "kept").mkdir(parents=True)
        (root / "kept/same").write_text("same")
        (root / "changed").write_text(root.name)
    (incoming / "folder").mkdir()
    (incoming / "folder/new").write_text("new")
    (source / "folder").write_text("was a file")
    (incoming / "file").write_text("was a folder")
    (source / "file").mkdir()
    (source / "gone").mkdir()
    (source / "gone/old").write_text("old")
    # The incoming files are older than the last build, as in a checkout of an older commit.
    for path in [*incoming.rglob("*"), *source.rglob("*"), source]:
        os.utime(path, (1_000, 1_000))

    source_mirror.mirror(incoming, source)

    def files(root: Path) -> dict[str, str]:
        return {
            str(path.relative_to(root)): path.read_text()
            for path in root.rglob("*")
            if path.is_file()
        }

    assert files(source) == files(incoming)
    assert (source / "kept").stat().st_mtime == 1_000
    assert (source / "kept/same").stat().st_mtime == 1_000
    assert (source / "changed").stat().st_mtime > 1_000
    # Cargo sees a removed file by the time of its folder.
    assert source.stat().st_mtime > 1_000
