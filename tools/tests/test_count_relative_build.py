"""A relative count's builds, with the real count script and Cargo on a small workspace."""

import io
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any

import pytest

from vellum_tools import bench, calibration, count_gate, count_relative, source_mirror

GATE = count_gate.Gate("lucca_counts::decide::*", 0, 1.0)


def git(repo: Path, *args: str) -> None:
    subprocess.run(["git", "-C", str(repo), *args], capture_output=True, check=True)


# The benchmark of the small workspace below. A constant compiled into `altered` and a data file
# found through the package's own path make up its count, so that a crate or a file left over
# from the other checkout would change the verdict.
SMALL_BENCH = """
fn main() {
    let name = std::env::args().last().unwrap();
    let corpus = concat!(env!("CARGO_MANIFEST_DIR"), "/corpus");
    let read: u64 = std::fs::read_to_string(corpus).unwrap().trim().parse().unwrap();
    let count = gungraun::BASE + altered::COST + read;
    let (module, id) = name.rsplit_once("::").unwrap();
    println!(r#"{{"module_path": "{module}", "id": "{id}", "profiles": [{{"tool": "Callgrind", "data": {{"total": {{"metrics": {{"Ir": {{"values": {{"new": {count}}}}}}}}}}}}}]}}"#);
}
"""


def small_workspace(repo: Path) -> None:
    """A committed Cargo workspace with the count gate's benchmarks and two dependencies."""
    benches = {"lucca_counts"}
    benches.update(name.split("::")[0] for name in count_gate.TRACKED.values())
    targets = "".join(
        f'[[bench]]\nname = "{name}"\npath = "count.rs"\nharness = false\n'
        for name in sorted(benches)
    )
    files = {
        "Cargo.toml": (
            '[workspace]\nmembers = ["engine/crates/*", "modules/*/rules"]\n'
            'resolver = "3"\n'
        ),
        "modules/example/rules/Cargo.toml": (
            '[package]\nname = "example_rules"\nversion = "0.0.0"\nedition = "2024"\n'
        ),
        "modules/example/rules/src/lib.rs": "",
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


def native_workspace(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> tuple[Path, Path]:
    """Log rustc's real invocations for each run of the native script."""
    if sys.platform != "linux" or shutil.which("cargo") is None:
        pytest.skip("builds in the native count shell")
    monkeypatch.setattr(bench.vm_host, "NATIVE", True)
    repo = tmp_path / "repo"
    small_workspace(repo)
    compiled: Path = tmp_path / "compiled"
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
    monkeypatch.setattr(count_gate, "observe_runtime", lambda _: {"rustc": "one"})
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    (tmp_path / "cache").mkdir()
    return repo, compiled


def test_relative_counts_rebuild_only_what_differs(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Runs the real script and Cargo on a workspace in which one of two dependencies differs."""
    compiled: Path
    repo, compiled = native_workspace(tmp_path, monkeypatch)
    crates = repo / "engine/crates"
    commands: list[list[str]] = []
    run: Callable[..., Any] = subprocess.run

    def recording(cmd: list[str], *args: Any, **kwargs: Any) -> Any:
        commands.append(cmd)
        return run(cmd, *args, **kwargs)

    monkeypatch.setattr(subprocess, "run", recording)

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

    # The next attempt reuses the base's stored count and builds only this checkout.
    (crates / "altered/src/lib.rs").write_text("pub const COST: u64 = 20_000;")
    code, verdict, built = compare()
    assert code == 1
    assert "1,000,007 instructions before, 1,020,008 after" in verdict
    assert "over the 1.0% tolerance" in verdict
    assert built == ["altered"]
    # The base's sources come from git's objects: no comparison checks them out first.
    assert any("archive" in cmd for cmd in commands)
    assert not any("worktree" in cmd for cmd in commands)


class Comparisons:
    """Relative counts of the small workspace, with the sides each one builds and counts."""

    def __init__(
        self, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
    ) -> None:
        self.capsys = capsys
        self.counted: list[str] = []
        run_count: Callable[..., tuple[int, str]] = bench.run_count

        def recording(*args: Any, **kwargs: Any) -> tuple[int, str]:
            root = kwargs.get("root")
            is_base = isinstance(root, bench.vm_host.Commit)
            self.counted.append("base" if is_base else "checkout")
            return run_count(*args, **kwargs)

        monkeypatch.setattr(bench, "run_count", recording)

    def run(self) -> tuple[int, str, list[str]]:
        """The exit code, the counts before and after (empty when nothing was judged), and
        the sides that were counted."""
        self.counted.clear()
        code = count_relative.relative_gate("HEAD")
        verdict = next(
            (x for x in self.capsys.readouterr().err.splitlines() if " before," in x),
            "",
        )
        return code, verdict, list(self.counted)


def commit_all(repo: Path) -> None:
    git(repo, "add", ".")
    git(repo, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "change")


def test_a_stored_base_count_is_reused_only_for_the_same_inputs(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    repo: Path
    repo, _ = native_workspace(tmp_path, monkeypatch)
    cost = repo / "engine/crates/altered/src/lib.rs"
    comparisons = Comparisons(monkeypatch, capsys)

    cost.write_text("pub const COST: u64 = 5_000;")
    first = comparisons.run()
    assert first[0] == 0 and first[2] == ["base", "checkout"]
    # The same comparison again gives the same counts and decision with one build fewer.
    assert comparisons.run() == (*first[:2], ["checkout"])

    # Another compiler or other build flags count the base again.
    monkeypatch.setattr(count_gate, "observe_runtime", lambda _: {"rustc": "two"})
    assert comparisons.run() == first
    monkeypatch.setenv("CARGO_PROFILE_BENCH_OPT_LEVEL", "1")
    assert comparisons.run() == first
    monkeypatch.delenv("CARGO_PROFILE_BENCH_OPT_LEVEL")
    assert comparisons.run()[2] == ["checkout"]

    # A new base is counted from its own sources, although the target holds the artifacts of
    # the checkout and the old base. Against it, the same checkout gives another decision.
    commit_all(repo)
    cost.write_text("pub const COST: u64 = 30_000;")
    code, verdict, counted = comparisons.run()
    assert (code, counted) == (1, ["base", "checkout"])
    assert "1,005,007 instructions before, 1,030,007 after" in verdict

    # A clean checkout of the base is the same commit, so nothing is counted twice.
    commit_all(repo)
    code, verdict, counted = comparisons.run()
    assert (code, counted) == (0, ["base"])
    assert "1,030,007 instructions before, 1,030,007 after" in verdict


def test_a_failed_side_never_passes_or_stores_a_count(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    repo: Path
    repo, _ = native_workspace(tmp_path, monkeypatch)
    cost = repo / "engine/crates/altered/src/lib.rs"
    comparisons = Comparisons(monkeypatch, capsys)

    cost.write_text("pub const COST: u64 = broken;")
    commit_all(repo)
    cost.write_text("pub const COST: u64 = 0;")
    for _ in range(2):
        code, verdict, counted = comparisons.run()
        assert code != 0 and not verdict
        assert counted == ["base"]

    # A checkout that fails before its base is counted leaves the base uncounted.
    monkeypatch.setattr(bench, "native_count_owns_target", lambda *_: True)
    commit_all(repo)
    cost.write_text("pub const COST: u64 = broken;")
    code, verdict, counted = comparisons.run()
    assert code != 0 and not verdict
    assert counted == ["checkout"]

    # Without the tools' versions, no count is stored or reused.
    def unknown(_root: Path) -> dict[str, str]:
        raise calibration.SetupError("unknown tools")

    monkeypatch.setattr(count_gate, "observe_runtime", unknown)
    cost.write_text("pub const COST: u64 = 1;")
    for _ in range(2):
        code, _, counted = comparisons.run()
        assert (code, counted) == (0, ["checkout", "base"])


def test_a_commit_sends_the_files_a_checkout_of_it_holds(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo = tmp_path / "repo"
    files = {".gitattributes": "*.txt text eol=crlf\n", "engine/a.txt": "one\n"}
    for name, text in {**files, "tools/unsent": "two\n"}.items():
        path = repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(text.encode())
    (repo / "engine/run").write_text("#!/bin/sh\n")
    (repo / "engine/run").chmod(0o755)
    git(repo, "init", "-q")
    git(repo, "add", ".")
    git(repo, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "base")
    checkout = tmp_path / "checkout"
    git(repo, "worktree", "add", "-q", "--detach", str(checkout))
    monkeypatch.setattr(bench.paths, "REPO", repo)

    sent = io.BytesIO()
    with tempfile.TemporaryFile() as archive:
        # `modules` is in neither, as a folder that an older commit lacks.
        bench.vm_host.Commit("HEAD").archive(("engine", "modules"), archive)
        archive.seek(0)
        sent.write(archive.read())
    sent.seek(0)
    with tarfile.open(fileobj=sent) as tar:
        members = [member for member in tar if member.isfile()]
        assert sorted(member.name for member in members) == [
            "engine/a.txt",
            "engine/run",
        ]
        for member in members:
            content = tar.extractfile(member)
            assert content is not None
            assert content.read() == (checkout / member.name).read_bytes()
            assert member.mode & 0o755 == member.mode


def test_counts_are_reused_across_commits_with_the_same_inputs(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo: Path
    repo, compiled = native_workspace(tmp_path, monkeypatch)
    setup = count_gate.CalibratedGate(
        calibration.Profile("native", "baseline", "fixture", {}, {}), GATE
    )

    def head() -> str:
        result = count_gate.measured_commit(repo)
        assert result is not None
        return result

    def commit(path: Path, value: str) -> None:
        path.write_text(value)
        git(repo, "add", str(path))
        git(
            repo, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "change"
        )

    code, out, recorded = count_gate.measure(setup, head())
    assert (code, recorded) == (0, True)
    assert count_gate.champion_total(out) == 1_000_007

    commit(repo / "README.md", "The next worker starts from a new staging revision.")
    compiled.unlink()
    assert count_gate.measure(setup, head(), base=True) == (0, out, True)
    assert not compiled.exists()

    corpus = repo / "engine/crates/vellum_bench/corpus"
    commit(corpus, "8")
    code, out, recorded = count_gate.measure(setup, head(), base=True)
    assert (code, recorded) == (0, True)
    assert count_gate.champion_total(out) == 1_000_008

    # A base that does not build stores no count.
    commit(repo / "engine/crates/altered/src/lib.rs", "pub const COST: u64 = x;")
    broken = head()
    for _ in range(2):
        code, _, recorded = count_gate.measure(setup, broken, base=True)
        assert code != 0 and not recorded

    key = count_gate.count_key(head(), setup)
    commit(repo / ".gitattributes", "engine/** text eol=lf\n")
    assert count_gate.count_key(head(), setup) != key


def test_queued_gate_builds_reuse_the_pack_and_recheck_generated_sources(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    first, compiled = native_workspace(tmp_path, monkeypatch)
    crate = first / "engine/crates/altered"
    (first / "data").mkdir()
    (first / "data/cost").write_text("12")
    (crate / "build.rs").write_text("""
fn main() {
    println!("cargo:rerun-if-changed=../../../data/cost");
    let cost = std::fs::read_to_string("../../../data/cost").unwrap();
    let file = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("cost.rs");
    std::fs::write(file, format!("pub const COST: u64 = {cost};")).unwrap();
}
""")
    (crate / "src/lib.rs").write_text('include!(concat!(env!("OUT_DIR"), "/cost.rs"));')
    other = tmp_path / "other"
    shutil.copytree(first, other)
    build: list[str] = count_gate.parallel_gate_build(GATE)
    body: str = count_gate.parallel_gate_body(GATE, jobs=1)
    # A restored pack has already built the first checkout in its original location.
    script = bench.count_script("", build, bench.GATE_NAME, str(first), [])
    subprocess.run(["bash", "-c", script], cwd=first / "engine", check=True)
    assert {"altered", "gungraun"} <= set(compiled.read_text().split())
    compiled.write_text("")

    def measure(root: Path, key: str) -> int | None:
        code, out = bench.run_count(
            build, bench.GATE_NAME, body=body, root=root, key=key
        )
        assert code == 0
        return count_gate.champion_total(out)

    # Both requests are in the queue before either can inspect the target.
    queue = tmp_path / "bench-queue/waited-for"
    monkeypatch.delenv("VELLUM_LOW_PRIORITY", raising=False)
    with ThreadPoolExecutor(max_workers=2) as pool:
        with bench.system.file_lock(tmp_path / "bench-count.lock"):
            runs = []
            for i, root in enumerate((first, other), 1):
                future = pool.submit(measure, root, root.name)
                runs.append(future)
                deadline = time.monotonic() + 30
                while not (queue / str(i)).exists():
                    if future.done():
                        future.result()
                    assert time.monotonic() < deadline
                    time.sleep(0.01)
        assert [run.result() for run in runs] == [1_000_019, 1_000_019]
    assert not {"altered", "gungraun"} & set(compiled.read_text().split())
    assert (tmp_path / "bench-counts/other").is_file()
    assert compiled.read_text().split().count("lucca_counts") == 1

    # The binaries must read the corpus from the mirror, even without a rebuild.
    (other / "engine/crates/vellum_bench/corpus").write_text("8")
    compiled.write_text("")
    assert measure(other, "corpus") == 1_000_020
    assert not compiled.read_text()

    # The source is older and the same size. A changed generator input must still
    # rebuild its consumer, while the unrelated dependency stays warm.
    cost = other / "data/cost"
    cost.write_text("34")
    os.utime(cost, (1000, 1000))
    compiled.write_text("")
    assert measure(other, "changed") == 1_000_042
    built = compiled.read_text().split()
    assert "altered" in built and "gungraun" not in built

    # A failed generator cannot publish the previous executable's result.
    cost.write_text("invalid")
    code, _ = bench.run_count(
        build, bench.GATE_NAME, body=body, root=other, key="broken"
    )
    assert code != 0
    assert not (tmp_path / "bench-counts/broken").exists()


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
