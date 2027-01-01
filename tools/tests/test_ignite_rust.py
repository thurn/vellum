"""The Rust families' adapter for Ignite: how it reads each tool's output into one result per
check, and that it imports none of the orchestration the switch deletes."""

import json
import os
import shutil
import subprocess
import sys
import tomllib
from collections.abc import Callable, Iterable, Iterator
from pathlib import Path, PurePosixPath

import pytest

from vellum_tools import card_files, card_store, ignite, paths, workspace
from vellum_tools.ignite import card_scenarios, client, clippy_iteration, rust
from vellum_tools.ignite import card_text as card_text_checks
from vellum_tools.render_diff import Diff

from .test_ignite_inputs import read_by

FORBIDDEN: list[str] = str(
    "tokens lanes step_runner selection rust_fit python_fit runlog runstore verdicts budget "
    "hang flaky bisect slow_ci sweep nightly warm caches incidents deadline clock check_value "
    "checks"
).split()


def test_the_adapter_imports_no_orchestration() -> None:
    code = (
        "import sys, vellum_tools.ignite.rust; "
        "print(' '.join(m for m in sys.modules if m.startswith('vellum_tools.')))"
    )
    loaded = subprocess.run(
        [sys.executable, "-c", code], capture_output=True, text=True, check=True
    ).stdout.split()
    assert not [m for m in loaded if m.removeprefix("vellum_tools.") in FORBIDDEN]


def message(reason: str, package_id: str, **fields: object) -> str:
    return json.dumps({"reason": reason, "package_id": package_id, **fields})


KERNEL = "path+file:///w/engine/crates/vellum_kernel#0.1.0"
RULES = "path+file:///w/engine/crates/vellum_rules#vellum_rules@0.1.0"
BUILD_FINISHED: str = json.dumps({"reason": "build-finished", "success": True})


def test_clippy_fails_a_package_with_a_warning_and_passes_one_without() -> None:
    warning = {
        "level": "warning",
        "message": "needless borrow",
        "rendered": "warning: needless borrow\n",
        "spans": [
            {
                "is_primary": True,
                "file_name": "crates/vellum_rules/src/a.rs",
                "line_start": 7,
            }
        ],
    }
    output = "\n".join(
        [
            message("compiler-artifact", KERNEL),
            message("compiler-message", RULES, message=warning),
            "not json",
            BUILD_FINISHED,
        ]
    )
    results = rust.clippy_results(
        output, ["vellum_kernel", "vellum_rules", "vellum_cli"], 0
    )
    assert results == [
        ignite.Result("clippy:vellum_kernel", "pass"),
        ignite.Result(
            "clippy:vellum_rules",
            "fail",
            "warning: needless borrow",
            "engine/crates/vellum_rules/src/a.rs:7",
        ),
        ignite.Result(
            "clippy:vellum_cli",
            "incomplete",
            "cargo clippy exited with status 0 without reporting an artifact for this package",
        ),
    ]


def test_a_note_alone_is_no_failure() -> None:
    note = {"level": "note", "message": "for more information", "spans": []}
    output = "\n".join(
        [
            message("compiler-artifact", KERNEL),
            message("compiler-message", KERNEL, message=note),
            BUILD_FINISHED,
        ]
    )
    assert rust.clippy_results(output, ["vellum_kernel"], 0) == [
        ignite.Result("clippy:vellum_kernel", "pass")
    ]


@pytest.mark.parametrize(
    ("returncode", "finished", "evidence"),
    [
        (0, "", "without a successful build-finished message"),
        (1, BUILD_FINISHED, "status 1 before confirming the package result"),
    ],
)
def test_clippy_requires_a_successful_build_to_report_a_pass(
    returncode: int, finished: str, evidence: str
) -> None:
    output = "\n".join([message("compiler-artifact", KERNEL), finished])
    result = rust.clippy_results(output, ["vellum_kernel"], returncode)[0]
    assert result.outcome == "incomplete"
    assert evidence in result.message


def test_doctests_pass_only_if_every_batch_passes() -> None:
    both_ok = "running 2 tests\ntest result: ok. 2 passed\n\nrunning 1 test\ntest result: ok. 1 passed\n"
    second_failed = "running 2 tests\ntest result: ok. 2 passed\n\nrunning 1 test\ntest result: FAILED. 0 passed; 1 failed\n"
    assert rust.doctest_result(both_ok, "vellum_card") == ignite.Result(
        "doctests:vellum_card", "pass"
    )
    failed = rust.doctest_result(second_failed, "vellum_card")
    assert failed is not None and failed.outcome == "fail"
    assert rust.doctest_result("error: could not compile", "vellum_card") is None


def test_has_doctest_skips_text_blocks() -> None:
    assert rust.has_doctest("/// ```\n/// let a = 1;\n/// ```\n")
    assert not rust.has_doctest("/// ```text\n/// not rust\n/// ```\n")


def test_a_check_reads_the_package_whose_source_its_target_compiles() -> None:
    def package(name: str, *sources: str) -> dict[str, object]:
        return {
            "name": name,
            "manifest_path": f"/w/engine/crates/{name}/Cargo.toml",
            "targets": [{"src_path": f"/w/engine/crates/{path}"} for path in sources],
        }

    metadata = json.dumps(
        {
            "packages": [
                package("vellum_rules", "vellum_rules/src/lib.rs"),
                package(
                    "vellum_rules_unit_tests",
                    "vellum_rules_unit_tests/src/lib.rs",
                    "vellum_rules_unit_tests/../vellum_rules/src/lib.rs",
                ),
            ]
        }
    )
    chosen = rust.parse_packages(metadata, Path("/w"))
    assert rust.per_package("clippy", chosen) == [
        ignite.Listed("clippy:vellum_rules", ["crate:vellum_rules"]),
        ignite.Listed(
            "clippy:vellum_rules_unit_tests",
            ["crate:vellum_rules_unit_tests", "crate:vellum_rules"],
        ),
    ]


def test_card_api_doctests_replace_the_package_check_and_require_a_match() -> None:
    package = rust.Package("vellum_card", "engine/crates/vellum_card", [])
    assert rust.doctests_list([package]) == [
        ignite.Listed("doctests:vellum_card_api", ["crate:vellum_card"])
    ]
    result = rust.doctest_result("test result: ok. 0 passed", "vellum_card_api")
    assert result is not None and result.outcome == "fail"


def test_unformatted_names_each_file_once() -> None:
    output = "Diff in /w/rust/a.rs:12:\n-x\n+y\nDiff in /w/rust/a.rs:40:\nDiff in /w/rust/b.rs at line 3:\n"
    assert rust.unformatted(output) == {
        Path("/w/rust/a.rs"): "12",
        Path("/w/rust/b.rs"): "3",
    }


def test_allocations_run_selects_exact_targets_in_one_cargo_call(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    target = {"kind": ["test"], "name": "allocations"}
    search = tmp_path / "engine/crates/vellum_search"
    bench = tmp_path / "engine/crates/bench"
    search_binary: Path = tmp_path / "target/debug/deps/allocations-1"
    bench_binary = tmp_path / "target/debug/deps/allocations-2"
    listing: str = "\n".join(
        [
            message(
                "compiler-artifact",
                f"path+{search.as_uri()}#0.1.0",
                target=target,
                executable=str(search_binary),
                manifest_path=str(search / "Cargo.toml"),
                fresh=True,
            ),
            message(
                "compiler-artifact",
                f"path+{bench.as_uri()}#vellum_bench@0.1.0",
                target=target,
                executable=str(bench_binary),
                manifest_path=str(bench / "Cargo.toml"),
                fresh=True,
            ),
            message(
                "compiler-artifact",
                "path+file:///other#0.1.0",
                target={"kind": ["bin"], "name": "allocations"},
                executable="target/debug/allocations",
                manifest_path="other/Cargo.toml",
            ),
            BUILD_FINISHED,
        ]
    )
    calls: list[tuple[list[str], Path]] = []

    def run(
        args: list[str], *, cwd: Path, **_: object
    ) -> subprocess.CompletedProcess[str]:
        calls.append((args, cwd))
        if args[0] == "cargo":
            return subprocess.CompletedProcess[str](args, 0, listing)
        if args == [str(search_binary)]:
            return subprocess.CompletedProcess[str](args, 0, "")
        return subprocess.CompletedProcess[str](args, 101, "Unexpected allocation\n")

    monkeypatch.setattr(subprocess, "run", run)
    results = rust.allocations_run(
        ["allocations:vellum_search", "allocations:other", "allocations:vellum_bench"]
    )
    assert results == [
        ignite.Result("allocations:vellum_search", "pass"),
        ignite.Result("allocations:vellum_bench", "fail", "Unexpected allocation"),
    ]
    assert calls == [
        (
            [
                "cargo",
                "test",
                "--locked",
                "--quiet",
                "--no-run",
                "--test",
                "allocations",
                "--message-format",
                "json-render-diagnostics",
                "-p",
                "vellum_search",
                "-p",
                "other",
                "-p",
                "vellum_bench",
            ],
            paths.ENGINE,
        ),
        ([str(search_binary)], search),
        ([str(bench_binary)], bench),
    ]


def test_the_allocations_listing_declares_what_decides_it() -> None:
    """`list_inputs_complete` holds only while every manifest and every test file that can
    add an `allocations` target is declared."""
    manifest = tomllib.loads((paths.REPO / "ignite/checks/rust.toml").read_text())
    family = manifest["family"]["allocations"]
    assert family["list_inputs_complete"]
    declared = {
        file.relative_to(paths.REPO).as_posix()
        for pattern in family["list_inputs"]
        if "engine/cards/" not in pattern
        for file in paths.REPO.glob(pattern)
    }
    declared.update(
        f"engine/cards/{name}/Cargo.toml"
        for name in workspace.local_packages(paths.REPO)
        if name.startswith("cards_")
        and "engine/cards/*/Cargo.toml" in family["list_inputs"]
    )
    packages = rust.packages()
    chosen = [p for p in packages if rust.has_allocations(p)]
    assert chosen
    needed = {f"{p.dir}/Cargo.toml" for p in packages}
    needed |= {f"{p.dir}/tests/allocations.rs" for p in chosen}
    assert needed <= declared


MATCH = Diff(lines=[], causes=[])
WORDING = Diff(lines=["Card: draw [-a-] {+one+} card ."], causes=[])


def test_card_text_reports_each_card_file() -> None:
    named = {"card-text:c/s/match": "Match", "card-text:c/s/off": "Off"}
    diffs = {"Match": MATCH, "Off": WORDING}
    stale = {"reason": "wording", "note": "n", "diff": []}
    results = card_text_checks.results_for(
        named,
        diffs,
        {"Gone": stale},
        set(),
        [*named, "card-text:c/s/unknown", card_text_checks.ALLOWLIST_CHECK],
    )
    outcomes = {r.check: r.outcome for r in results}
    assert outcomes == {
        "card-text:c/s/match": "pass",
        "card-text:c/s/off": "fail",
        "card-text:c/s/unknown": "fail",
        card_text_checks.ALLOWLIST_CHECK: "fail",
    }
    assert "Gone has an entry but no card file" in results[-1].message


def test_card_text_list_digests_isolate_unrelated_card_edits(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from vellum_tools import card_store, card_text

    cards = tmp_path / "engine/cards/c/m20"
    cards.mkdir(parents=True)
    alpha, beta = cards / "alpha.rs", cards / "beta.rs"
    alpha.write_text("", encoding="utf-8")
    beta.write_text("", encoding="utf-8")
    store_path = tmp_path / "card-store.tsv"
    rec = lambda n: {
        "name": n,
        "scryfall_id": n,
        "first_set": "m20",
        "faces": [{"name": n, "oracle_text": ""}],
    }
    card_store.write(
        store_path,
        [card_store.line("card", n, rec(n)) for n in ("Alpha", "Beta", "Gamma")],
    )
    allowlist = tmp_path / "allowlist.json"
    allowlist.write_text(json.dumps({"Alpha": {"reason": "wording", "note": "n"}}))
    monkeypatch.setattr(paths, "REPO", tmp_path)
    monkeypatch.setattr(card_files, "CARDS", tmp_path / "engine/cards")
    monkeypatch.setattr(card_store, "STORE", store_path)
    monkeypatch.setattr(card_text, "ALLOWLIST", allowlist)

    first = {item.check: item for item in rust.card_text_list()}
    unrelated = cards.parent.parent / "other" / "lea"
    unrelated.mkdir(parents=True)
    (unrelated / "other.rs").touch()
    searched: list[Path] = []
    real_glob: Callable[[Path, str], Iterator[Path]] = Path.glob

    def observe_glob(path: Path, pattern: str) -> Iterator[Path]:
        searched.append(path)
        return real_glob(path, pattern)

    with monkeypatch.context() as patch:
        patch.setattr(Path, "glob", observe_glob)
        assert rust.card_text_list(["c"]) == [
            first["card-text:c/m20/alpha"],
            first["card-text:c/m20/beta"],
        ]
        assert searched == [cards.parent]
    assert "card-text:other/lea/other" in {item.check for item in rust.card_text_list()}
    assert first["card-text:c/m20/alpha"].inputs == ["engine/cards/c/m20/alpha.rs"]
    assert first["card-text:c/m20/beta"].digest == card_text_checks.CARD_TEXT_DIGEST
    assert first[card_text_checks.ALLOWLIST_CHECK].inputs == [
        "data/card-text-allowlist.json",
        "engine/cards/c/m20/alpha.rs",
    ]
    assert first[card_text_checks.ALLOWLIST_CHECK].digest is not None

    (cards / "gamma.rs").write_text("", encoding="utf-8")
    second = {item.check: item for item in rust.card_text_list()}
    assert second["card-text:c/m20/alpha"] == first["card-text:c/m20/alpha"]
    assert (
        second[card_text_checks.ALLOWLIST_CHECK]
        == first[card_text_checks.ALLOWLIST_CHECK]
    )

    alpha.unlink()
    third = {item.check: item for item in rust.card_text_list()}
    assert third[card_text_checks.ALLOWLIST_CHECK].inputs == [
        "data/card-text-allowlist.json"
    ]
    assert (
        third[card_text_checks.ALLOWLIST_CHECK].digest
        != first[card_text_checks.ALLOWLIST_CHECK].digest
    )

    manifest = tomllib.loads(
        (Path(__file__).resolve().parents[2] / "ignite/checks/rust.toml").read_text()
    )
    family = manifest["family"]["card-text"]
    assert family["digest_inputs"] == [
        "engine/cards/*/*/*.rs",
        "data/card-text-allowlist.json",
    ]
    assert family["list_groups"][-2:] == ["card-text", "groups"]
    assert "tools/src/vellum_tools/render_phrases.py" in family["inputs"]
    assert "crate-lib:vellum_cards" in manifest["product"]["engine-scenario"]["inputs"]
    assert manifest["product"]["engine-scenario"]["grows"] is True
    assert manifest["product"]["engine-cli"]["grows"] is True


def test_scenario_product_inputs_skip_only_test_modules() -> None:
    checks = paths.REPO / "ignite" / "checks"
    product = tomllib.loads((checks / "rust.toml").read_text())["product"]
    for name in ("engine-scenario", "engine-cli"):
        build = product[name]
        skips = build["skips_test_modules"]
        assert skips is True
        inputs = build["inputs"]
        test_file = "engine/crates/vellum_kernel/src/payable/tests.rs"
        assert read_by(test_file, inputs)
        assert not read_by(test_file, inputs, skips_test_modules=skips)
        for path in (
            "engine/cards/cards_1993/lea/lightning_bolt.rs",
            "engine/crates/vellum_cards/src/registry.rs",
            "engine/crates/vellum_card/src/lib.rs",
            "Cargo.toml",
            "engine/crates/vellum_card/Cargo.toml",
        ):
            assert read_by(path, inputs, skips_test_modules=skips), (name, path)


def test_ignite_platform_test_product_keeps_unit_test_modules() -> None:
    manifest = paths.REPO / "ignite" / "checks" / "rest.toml"
    build = tomllib.loads(manifest.read_text())["product"]["ignite-platform-tests"]
    assert "skips_test_modules" not in build


def test_report_appends_to_the_results_file(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    target = tmp_path / "results.jsonl"
    monkeypatch.setenv(ignite.RESULTS_ENV, str(target))
    ignite.report([ignite.Result("clippy:a", "pass")])
    ignite.report([ignite.Result("clippy:b", "fail", "bad", "x.rs:1")])
    lines = [json.loads(line) for line in target.read_text().splitlines()]
    assert lines == [
        {"check": "clippy:a", "outcome": "pass"},
        {"check": "clippy:b", "outcome": "fail", "message": "bad", "at": "x.rs:1"},
    ]


def test_clippy_uses_target_rustflags_on_targets_with_config_rustflags() -> None:
    import platform

    expected = (
        'target.x86_64-pc-windows-msvc.rustflags=["--cap-lints=warn", "--cfg=lint_only"]'
        if sys.platform == "win32"
        else (
            'target.x86_64-unknown-linux-gnu.rustflags=["--cap-lints=warn", "--cfg=lint_only"]'
            if sys.platform == "linux" and platform.machine() in ("x86_64", "AMD64")
            else 'build.rustflags=["--cap-lints=warn", "--cfg=lint_only"]'
        )
    )
    assert expected in rust.clippy()


def test_clippy_hashes_no_set_crate_that_its_build_leaves_out() -> None:
    """The `cfg` that the `clippy` family says its build sets is the one the command passes, and
    `vellum_cards` keeps its whole list of set crates under it."""
    checks = tomllib.loads((paths.REPO / "ignite/checks/rust.toml").read_text())
    cfg = checks["family"]["clippy"]["build_cfg"]
    assert any(f'"--cfg={cfg}"' in setting for setting in rust.clippy())
    manifest = tomllib.loads(
        (paths.ENGINE / "crates/vellum_cards/Cargo.toml").read_text()
    )
    left_out = manifest["target"][f"cfg(not({cfg}))"]["dependencies"]
    listed = {
        name
        for name in workspace.local_packages(paths.REPO)
        if name.startswith("cards_")
    }
    assert set(left_out) == listed


def test_rust_tests_build_no_set_crate_for_the_rules_package() -> None:
    """Both the product and nextest must stay scoped to the packages asked for, and the rules'
    integration tests must not depend on a set crate, even through another package: every edit to
    `vellum_card` would then compile those sets again before a rules test runs. A test that plays
    printed cards goes in `engine/crates/vellum_cards/tests/real_decks/`."""
    checks = tomllib.loads((paths.REPO / "ignite/checks/rust.toml").read_text())
    family = checks["family"]["rust"]
    product = checks["product"]["rust-tests"]
    for command in (product["build"], family["list"], family["run"]):
        words = command.split()
        assert "{packages}" in words
        assert not {"--workspace", "-p", "--package"}.intersection(words)

    package = "vellum_rules_tests"
    tree = subprocess.run(
        ["cargo", "tree", "--locked", "--prefix", "none", "-p", package],
        cwd=paths.ENGINE,
        capture_output=True,
        text=True,
        check=True,
    )
    resolved = {line.split()[0] for line in tree.stdout.splitlines() if line.strip()}
    assert "vellum_rules" in resolved
    all_sets = {
        name
        for name in workspace.local_packages(paths.REPO)
        if name.startswith("cards_")
    }
    assert all_sets
    assert not resolved & {"vellum_cards", *all_sets}


def test_clippy_builds_no_set_crate_to_lint_another_package() -> None:
    """A dependency on a set crate that `lint_only` does not leave out makes each lint of the
    package, and of every package above it, compile that set crate, and run again when a card
    of it lands."""
    tables = ("dependencies", "dev-dependencies", "build-dependencies")
    found = [
        f"{file.parent.name}: {name}"
        for file in sorted(paths.ENGINE.glob("crates/*/Cargo.toml"))
        for manifest in [tomllib.loads(file.read_text())]
        for table in (
            manifest,
            *(
                target
                for cfg, target in manifest.get("target", {}).items()
                if cfg != "cfg(not(lint_only))"
            ),
        )
        for kind in tables
        for name in table.get(kind, {})
        if name.startswith("cards_")
    ]
    assert not found, (
        "keep a token's name in vellum_card_shared and look a card up in CARDS: "
        f"{found}"
    )


def test_clippy_build_and_run_scope_to_requested_packages(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    import tomllib

    from vellum_tools import paths, workspace

    manifest = tomllib.loads((paths.REPO / "ignite/checks/rust.toml").read_text())
    product = manifest["product"]["clippy"]
    assert product["dir"] == "engine"
    assert "{packages}" in str(product["build"])
    assert "crate-closure" in product["inputs"]

    # Listing emits the package name so Ignite can pass affected packages to the product build.
    fake_packages = [
        rust.Package("vellum_kernel", "engine/crates/vellum_kernel", []),
        rust.Package("vellum_rules", "engine/crates/vellum_rules", []),
    ]
    monkeypatch.setattr(rust, "packages", lambda: fake_packages)
    assert rust.LISTS["clippy"]() == [
        ignite.Listed("clippy:vellum_kernel", ["crate:vellum_kernel"], "vellum_kernel"),
        ignite.Listed("clippy:vellum_rules", ["crate:vellum_rules"], "vellum_rules"),
    ]

    seen: list[tuple[list[str], object]] = []

    def fake_build(
        command: list[str], **options: object
    ) -> subprocess.CompletedProcess[str]:
        seen.append((command, options.get("cwd")))
        return subprocess.CompletedProcess(command, 0)

    monkeypatch.setattr(subprocess, "run", fake_build)
    assert (
        rust.main(["clippy", "build", "-p", "vellum_kernel", "-p", "vellum_rules"]) == 0
    )
    assert seen == [
        (
            rust.clippy_command(["-p", "vellum_kernel", "-p", "vellum_rules"]),
            paths.ENGINE,
        )
    ]
    assert "--workspace" not in seen[0][0]
    start = len(rust._CLIPPY_PREFIX)
    assert seen[0][0][start : start + 4] == [
        "-p",
        "vellum_kernel",
        "-p",
        "vellum_rules",
    ]

    # Without explicit scope arguments, clippy build still checks the full engine side.
    seen.clear()
    assert rust.main(["clippy", "build"]) == 0
    assert seen == [(rust.clippy(), paths.ENGINE)]

    # clippy run scopes Cargo to the requested checks and still fails a package with a warning.
    warning = {
        "level": "warning",
        "message": "unused variable",
        "rendered": "warning: unused variable\n",
        "spans": [
            {
                "is_primary": True,
                "file_name": "crates/vellum_rules/src/lib.rs",
                "line_start": 4,
            }
        ],
    }
    output: str = "\n".join(
        [
            message("compiler-artifact", KERNEL),
            message("compiler-message", RULES, message=warning),
            BUILD_FINISHED,
        ]
    )
    run_commands: list[list[str]] = []

    def fake_run(
        command: list[str], **options: object
    ) -> subprocess.CompletedProcess[str]:
        run_commands.append(command)
        return subprocess.CompletedProcess(command, 0, stdout=output, stderr="")

    monkeypatch.setattr(subprocess, "run", fake_run)
    results = rust.clippy_run(["clippy:vellum_kernel", "clippy:vellum_rules"])
    assert len(run_commands) == 1
    assert "--workspace" not in run_commands[0]
    start = len(rust._CLIPPY_PREFIX)
    assert run_commands[0][start : start + 4] == [
        "-p",
        "vellum_kernel",
        "-p",
        "vellum_rules",
    ]
    assert results == [
        ignite.Result("clippy:vellum_kernel", "pass"),
        ignite.Result(
            "clippy:vellum_rules",
            "fail",
            "warning: unused variable",
            "engine/crates/vellum_rules/src/lib.rs:4",
        ),
    ]


@pytest.mark.parametrize("family", ["clippy", "client-clippy"])
def test_the_fix_verbs_of_a_landing_lint_and_fix_the_failed_packages(
    monkeypatch: pytest.MonkeyPatch, family: str
) -> None:
    """Each command of `[format] fixes` that runs this adapter names a verb it has, which runs
    `cargo clippy --fix` for the failed packages with the family's flags."""
    config = tomllib.loads((paths.REPO / "ignite.toml").read_text())
    [command] = [
        fix["command"]
        for fix in config["format"]["fixes"]
        if fix["families"] == [family]
    ]
    words = command.split()
    start = words.index("-m") + 1
    module, args = words[start], words[start + 1 : -1]
    main = {
        "vellum_tools.ignite.rust": rust.main,
        "vellum_tools.ignite.client": client.main,
    }[module]
    assert words[-1] == "{checks}"

    ran: list[tuple[list[str], object, object]] = []

    def fake_run(
        command: list[str], **options: object
    ) -> subprocess.CompletedProcess[str]:
        ran.append((command, options.get("cwd"), options.get("env")))
        return subprocess.CompletedProcess(command, 0)

    monkeypatch.setattr(subprocess, "run", fake_run)
    # A landing passes the failed checks of every family the rule names, and no other.
    assert main([*args, "rust-format:vellum_cli"]) == 0
    assert ran == []
    assert main([*args, f"{family}:kernel", f"{family}:rules"]) == 0
    [(cargo, cwd, env)] = ran
    scope = ["-p", "kernel", "-p", "rules"]
    fix = ["cargo", "clippy", "--locked", "--fix", "--allow-dirty", "--allow-staged"]
    # The flags of the family's own command, which follow its wrapper and packages.
    flags = rust.clippy_command(scope)[len(rust._CLIPPY_PREFIX) + len(scope) :]
    assert cargo == [*fix, *scope, *flags]
    assert cwd == paths.ENGINE
    assert env == rust.clippy_env(client=family == "client-clippy")


LIBRARIES_WITHOUT_TESTS = (
    "vellum_pad",
    "vellum_module_client",
    "vellum_module_client_testing",
)


@pytest.mark.parametrize("name", LIBRARIES_WITHOUT_TESTS)
def test_clippy_checks_a_library_without_tests_once(name: str) -> None:
    """`--all-targets` checks a library again under `cfg(test)` unless `test` and `bench` are
    off. A library that turns them off must hold no test, which would then never run.
    """
    package = paths.REPO / "client/crates" / name
    library = tomllib.loads((package / "Cargo.toml").read_text())["lib"]
    assert (library["test"], library["bench"]) == (False, False)
    source = (package / "src/lib.rs").read_text()
    assert "#[test]" not in source and "cfg(test)" not in source
    assert "mod " not in source, "check the new module's files for tests too"


@pytest.mark.parametrize("name", ["vellum_setup", "vellum_linux_launcher"])
def test_clippy_checks_a_binary_without_tests_once(name: str) -> None:
    """As for a library: a binary that turns `test` and `bench` off must hold no test. The
    package's library keeps both, so its tests are still built and checked.
    """
    package = paths.REPO / "client/crates" / name
    manifest = tomllib.loads((package / "Cargo.toml").read_text())
    (binary,) = manifest["bin"]
    assert (binary["test"], binary["bench"]) == (False, False)
    assert "lib" not in manifest
    source = (package / binary["path"]).read_text()
    assert "#[test]" not in source and "cfg(test)" not in source
    assert "mod " not in source, "check the new module's files for tests too"


@pytest.mark.parametrize(
    ("returncode", "level", "outcomes"),
    [
        (0, None, ["pass", "pass", "pass"]),
        (0, "warning", ["pass", "fail", "pass"]),
        (101, "error", ["incomplete", "fail", "incomplete"]),
    ],
)
def test_clippy_reports_every_library_without_tests(
    monkeypatch: pytest.MonkeyPatch,
    returncode: int,
    level: str | None,
    outcomes: list[str],
) -> None:
    ids = [
        f"path+file:///w/client/crates/{name}#0.1.0" for name in LIBRARIES_WITHOUT_TESTS
    ]
    lines = [message("compiler-artifact", package_id) for package_id in ids]
    if level:
        lines.append(
            message(
                "compiler-message", ids[1], message={"level": level, "message": "x"}
            )
        )
    lines.append(
        message("build-finished", "", success=returncode == 0),
    )
    monkeypatch.setattr(
        subprocess,
        "run",
        lambda command, **options: subprocess.CompletedProcess(
            command, returncode, stdout="\n".join(lines), stderr=""
        ),
    )
    results = rust.clippy_run(
        [f"client-clippy:{name}" for name in LIBRARIES_WITHOUT_TESTS],
        family="client-clippy",
        client=True,
    )
    assert [result.outcome for result in results] == outcomes


@pytest.mark.parametrize(
    "prepared_result",
    [
        "pass",
        "warning",
        "dependency warning",
        "outside warning",
        "cargo warning",
        "compile error",
        "error",
        "no proxy",
        "registry",
    ],
)
def test_iteration_clippy_scopes_to_one_package_and_preserves_strict_cargo_failures(
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    prepared_result: str,
) -> None:
    env: dict[str, str] = {"CARGO_HOME": "/pack/cargo"}
    monkeypatch.setattr(paths, "cargo_env", lambda: env)
    prefix = (
        ["cargo", "clippy", "--locked"]
        if prepared_result == "no proxy"
        else [
            "cargo",
            "check",
            "--locked",
            "--config",
            "build.rustc-workspace-wrapper='/pack/cargo/bin/clippy-driver'",
        ]
    )
    monkeypatch.setattr(
        rust, "_clippy_prefix", lambda given: prefix if given is env else []
    )
    package = "vellum_cards" if prepared_result == "registry" else "vellum_kernel"
    scope = ["-p", package]
    output: list[str] = [message("compiler-artifact", KERNEL), BUILD_FINISHED]
    warned = {
        "warning": KERNEL,
        "dependency warning": RULES,
        "outside warning": "registry+https://example.invalid#outside@1.0.0",
    }
    if prepared_result in warned:
        output.append(
            message(
                "compiler-message",
                warned[prepared_result],
                message={
                    "level": "warning",
                    "message": "unused variable",
                    "rendered": "warning: unused variable\n",
                },
            )
        )
    elif prepared_result == "compile error":
        output.append(
            message(
                "compiler-message",
                KERNEL,
                message={
                    "level": "error",
                    "message": "mismatched types",
                    "rendered": "error[E0308]: mismatched types\n",
                },
            )
        )
    seen: list[list[str]] = []

    def fake_run(
        command: list[str], **options: object
    ) -> subprocess.CompletedProcess[str]:
        assert options["env"] is env
        assert options["cwd"] == paths.ENGINE
        seen.append(command)
        if command[1] == "clippy":
            return subprocess.CompletedProcess(command, 101)
        status = 101 if prepared_result in ("error", "compile error") else 0
        stderr = (
            "warning: unused manifest key\n"
            if prepared_result == "cargo warning"
            else ""
        )
        return subprocess.CompletedProcess(command, status, "\n".join(output), stderr)

    monkeypatch.setattr(subprocess, "run", fake_run)
    passes = ("pass", "outside warning", "cargo warning", "registry")
    assert clippy_iteration.lint([package]) == (0 if prepared_result in passes else 101)
    expected = []
    if prepared_result != "no proxy":
        expected.append(
            [
                *rust.clippy_command(scope, env=env),
                "--keep-going",
                "--message-format=json",
                "--color=never",
            ]
        )
    if prepared_result in ("error", "no proxy"):
        strict = ["--all-targets", "--keep-going", "--", "-D", "warnings"]
        expected.append(["cargo", "clippy", *scope, *strict])
    assert seen == expected
    stderr = capsys.readouterr().err
    if prepared_result in ("warning", "dependency warning"):
        assert "error: unused variable" in stderr
    elif prepared_result == "compile error":
        assert "error[E0308]: mismatched types" in stderr


def test_iteration_clippy_reports_every_independent_target_and_passes_on_retry(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capfd: pytest.CaptureFixture[str]
) -> None:
    crate = tmp_path / "tiny"
    shared = crate / "shared"
    for directory in (crate / "src", crate / "tests", shared / "src"):
        directory.mkdir(parents=True)
    package = '[package]\nname = "{}"\nversion = "0.1.0"\nedition = "2024"\n'
    (crate / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["shared"]\nresolver = "3"\n'
        + package.format("tiny")
        + '[dependencies]\nshared = { path = "shared" }\n'
    )
    (shared / "Cargo.toml").write_text(package.format("shared"))
    (shared / "src/lib.rs").write_text("pub fn f() -> u8 { 1 }\n")
    (crate / "src/lib.rs").write_text("pub fn g() -> u8 { shared::f() }\n")
    first, second = crate / "tests/first.rs", crate / "tests/second.rs"
    first.write_text('#[test]\nfn t() { let _: u8 = "first"; }\n')
    second.write_text('#[test]\nfn t() { let _: u8 = "second"; }\n')
    shutil.copyfile(paths.REPO / "rust-toolchain.toml", crate / "rust-toolchain.toml")
    subprocess.run(
        ["cargo", "generate-lockfile"], cwd=crate, check=True, capture_output=True
    )
    monkeypatch.setattr(paths, "REPO", crate)
    monkeypatch.setattr(paths, "ENGINE", crate)
    monkeypatch.setattr(workspace, "side_packages", lambda _: ("tiny", "shared"))
    # One job at a time, so that without `--keep-going` Cargo stops at the first failure.
    monkeypatch.setenv("CARGO_BUILD_JOBS", "1")

    assert clippy_iteration.lint(["tiny"]) != 0
    errors = capfd.readouterr().err
    assert "tests/first.rs" in errors and "tests/second.rs" in errors

    first.write_text("#[test]\nfn t() { assert_eq!(tiny::g(), 1); }\n")
    second.write_text("#[test]\nfn t() { assert_eq!(tiny::g(), 1); }\n")
    (shared / "src/lib.rs").write_text("pub fn f() -> u8 { let unused = 2; 1 }\n")
    assert clippy_iteration.lint(["tiny"]) != 0
    assert "unused variable" in capfd.readouterr().err
    assert not (crate / "target/debug").exists(), "no second target was built"

    (shared / "src/lib.rs").write_text("pub fn f() -> u8 { 1 }\n")
    assert clippy_iteration.lint(["tiny"]) == 0
    # The retry still checks every target, so a lint in a test target fails it.
    second.write_text("#[test]\nfn t() { let unused = tiny::g(); }\n")
    assert clippy_iteration.lint(["tiny"]) != 0
    assert "tests/second.rs" in capfd.readouterr().err

    # A test target of the second package is checked only when the call names it too.
    second.write_text("#[test]\nfn t() { assert_eq!(tiny::g(), 1); }\n")
    (shared / "tests").mkdir()
    (shared / "tests/third.rs").write_text('#[test]\nfn t() { let _: u8 = "3"; }\n')
    assert clippy_iteration.lint(["tiny"]) == 0
    assert clippy_iteration.lint(["tiny", "shared"]) != 0
    assert "tests/third.rs" in capfd.readouterr().err


@pytest.mark.parametrize("prepared_result", ["pass", "warning", "cannot confirm"])
def test_iteration_clippy_lints_a_mixed_list_in_one_prepared_check(
    prepared_result: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    env: dict[str, str] = {"CARGO_HOME": "/pack/cargo"}
    monkeypatch.setattr(paths, "cargo_env", lambda: env)
    monkeypatch.setattr(rust, "_clippy_prefix", lambda _: ["cargo", "check"])
    monkeypatch.setattr(
        workspace, "side_packages", lambda _: ("vellum_kernel", "vellum_cards")
    )
    seen: list[tuple[str, list[str], bool]] = []

    def fake_run(
        command: list[str], **options: object
    ) -> subprocess.CompletedProcess[str]:
        named = [command[i + 1] for i, word in enumerate(command) if word == "-p"]
        seen.append((command[1], named, command[-2:] == ["-D", "warnings"]))
        if command[1] == "clippy":
            return subprocess.CompletedProcess(command, 101)
        output, status = BUILD_FINISHED, 0
        if prepared_result == "warning":
            warning = {"level": "warning", "rendered": "warning: unused\n"}
            warned = message("compiler-message", KERNEL, message=warning)
            output = f"{warned}\n{output}"
        elif prepared_result == "cannot confirm":
            status = 101
        return subprocess.CompletedProcess(command, status, output, "")

    monkeypatch.setattr(subprocess, "run", fake_run)
    named = ["vellum_kernel", "vellum_cards"]
    assert clippy_iteration.lint(named) == (0 if prepared_result == "pass" else 101)
    expected = [("check", named, False)]
    if prepared_result == "cannot confirm":
        expected.append(("clippy", named, True))
    assert seen == expected


# Card scenarios.

BOLT = "engine/cards/cards_1993/lea/lightning_bolt.rs"
BEND = "engine/cards/cards_2019_h1/war/bolt_bend.rs"
ROD = "engine/cards/cards_1993/lea/crystal_rod.rs"
CARD_FILES: dict[str, str] = {
    "Lightning Bolt": BOLT,
    "Bolt Bend": BEND,
    "Crystal Rod": ROD,
}


def sources(bend_digest: str) -> list[dict[str, object]]:
    return [
        {"card": "Lightning Bolt", "interaction": [], "digest": "bolt"},
        {
            "card": "Bolt Bend",
            "interaction": ["Lightning Bolt", "Not A File"],
            "digest": bend_digest,
        },
        {"card": "Crystal Rod", "interaction": [], "digest": "rod"},
    ]


def test_scenario_dump_follows_the_program_across_staging_trees(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    named = {path: name for name, path in CARD_FILES.items()}
    monkeypatch.setattr(card_scenarios, "card_names", lambda: named)
    calls: Path = tmp_path / "calls"
    verdict: str = json.dumps(
        {
            "card": card_scenarios.NAMES,
            "outcome": "pass",
            "failures": [],
            "unproven": [],
        }
    )

    def run_selected() -> None:
        results = card_scenarios.card_scenarios_run(
            [card_scenarios.NAMES_CHECK], emit=lambda _: None
        )
        assert [result.outcome for result in results] == ["pass"]

    def build(tree: str, plan: str) -> None:
        program = tmp_path / tree / "vellum_scenario"
        program.parent.mkdir(exist_ok=True)
        program.write_text(
            f"#!{sys.executable}\n"
            "import sys\n"
            f"with open({str(calls)!r}, 'a') as log: print(sys.argv[1], file=log)\n"
            "if sys.argv[1] == 'check':\n"
            f"    assert sys.stdin.read().splitlines() == [{card_scenarios.NAMES!r}]\n"
            f"    print({verdict!r})\n"
            "    sys.exit(0)\n"
            + "".join(f"print({json.dumps(row)!r})\n" for row in sources(plan)),
            encoding="utf-8",
        )
        program.chmod(0o755)
        monkeypatch.setattr(card_scenarios, "binary", lambda: program)

    build("base", "original")
    first = rust.card_scenarios_list()
    run_selected()
    # A sibling integration test changes on staging, outside the product's inputs.
    build("tip", "original")
    reused = rust.card_scenarios_list()
    assert reused == first
    run_selected()
    assert calls.read_text().splitlines() == ["sources", "check", "check"]

    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "clean"))
    assert rust.card_scenarios_list() == reused
    for plan in ("edited card", "edited shared helper"):
        build("tip", plan)
        changed = rust.card_scenarios_list()
        assert changed[1].digest != reused[1].digest
        assert changed[1].inputs == [BEND, BOLT]
        reused = changed
    assert calls.read_text().splitlines().count("sources") == 4


def test_adjacent_card_scenario_batches_share_spellings_for_the_same_store(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo = tmp_path / "tree"
    cards = repo / "engine/cards"
    for rel in (BOLT, BEND):
        path = repo / rel
        path.parent.mkdir(parents=True)
        path.touch()
    monkeypatch.setattr(paths, "REPO", repo)
    monkeypatch.setattr(card_files, "CARDS", cards)
    store: Path = repo / "card-store.tsv"
    monkeypatch.setattr(card_store, "STORE", store)

    def write_store(bend: str) -> None:
        card_store.write(
            store,
            [
                card_store.line("card", "Lightning Bolt", {"first_set": "lea"}),
                card_store.line("card", bend, {"first_set": "war"}),
            ],
        )

    write_store("Bolt Bend")
    program = tmp_path / "vellum_scenario"
    program.write_text(
        f"#!{sys.executable}\n"
        "import json, sys\n"
        "assert sys.argv[1] == 'check'\n"
        "for name in reversed(sys.stdin.read().splitlines()):\n"
        "    failures = ['missing witness'] if name == 'Bolt Bend' else []\n"
        "    outcome = 'fail' if failures else 'pass'\n"
        "    print(json.dumps(dict(card=name, outcome=outcome, failures=failures)))\n",
        encoding="utf-8",
    )
    program.chmod(0o755)
    monkeypatch.setattr(card_scenarios, "binary", lambda: program)

    scans: list[Path] = []
    store_names: Callable[[card_store.Store, card_store.Kind], list[str]] = (
        card_store.Store.names
    )

    def scan(store: card_store.Store, kind: card_store.Kind) -> list[str]:
        scans.append(store.path)
        return store_names(store, kind)

    monkeypatch.setattr(card_store.Store, "names", scan)
    bolt, bend, missing = (
        card_scenarios.check_name(repo / rel) for rel in (BOLT, BEND, ROD)
    )
    names, library = card_scenarios.NAMES_CHECK, card_scenarios.LIBRARY_CHECK
    first, second = [bolt, missing, names], [bend, library, bolt]

    def run(checks: list[str]) -> list[ignite.Result]:
        # Each CLI batch starts a fresh adapter process.
        card_files.spelled.cache_clear()
        streamed: list[ignite.Result] = []
        got = card_scenarios.card_scenarios_run(checks, emit=streamed.append)
        assert streamed == got
        return got

    shared = str(tmp_path / "shared")
    monkeypatch.setenv("VELLUM_CACHE", shared)
    before = [run(first), run(second)]
    assert scans == [store]
    assert [[(r.check, r.outcome) for r in batch] for batch in before] == [
        [(missing, "fail"), (names, "pass"), (bolt, "pass")],
        [(bolt, "pass"), (library, "pass"), (bend, "fail")],
    ]
    assert before[1][-1].message == "missing witness"

    for index, batch in enumerate((first, second)):
        monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / f"cold-{index}"))
        assert run(batch) == before[index]
    assert scans == [store] * 3

    # The shared store can change the name answering a file even when the file, store
    # size and modification time are the same. The neighboring card keeps its verdict.
    monkeypatch.setenv("VELLUM_CACHE", shared)
    original = store.stat()
    write_store("BOLT BEND")
    os.utime(store, ns=(original.st_atime_ns, original.st_mtime_ns))
    assert store.stat().st_size == original.st_size
    assert run(second) == [*before[1][:-1], ignite.Result(bend, "pass")]
    assert scans == [store] * 4


def test_card_scenarios_lists_each_card_file_with_its_own_inputs() -> None:
    named: dict[str, str | None] = {
        BOLT: "Lightning Bolt",
        BEND: "Bolt Bend",
        ROD: None,
    }
    listed = card_scenarios.listing(named, sources("bend"), CARD_FILES)
    assert [(entry.check, entry.inputs) for entry in listed] == [
        ("card-scenarios:cards_1993/lea/lightning_bolt", [BOLT]),
        # The cards its scenarios list as `interaction` that have files.
        ("card-scenarios:cards_2019_h1/war/bolt_bend", [BEND, BOLT]),
        # A file whose card the store lacks has no digest, and fails when it runs.
        ("card-scenarios:cards_1993/lea/crystal_rod", [ROD]),
    ]
    assert all(entry.digest for entry in listed[:2])
    assert not listed[2].digest


def test_a_change_to_one_cards_generated_scenarios_changes_only_its_digest() -> None:
    named: dict[str, str | None] = {BOLT: "Lightning Bolt", BEND: "Bolt Bend"}
    before = card_scenarios.listing(named, sources("bend"), CARD_FILES)
    unchanged = card_scenarios.listing(named, sources("bend"), CARD_FILES)
    assert unchanged == before

    changed = card_scenarios.listing(named, sources("bend again"), CARD_FILES)
    assert before[0] == changed[0]
    assert before[1].inputs == changed[1].inputs == [BEND, BOLT]
    assert before[1].digest != changed[1].digest


def test_the_names_are_the_checks_of_the_whole_listing_without_digests(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    named: dict[str, str | None] = {BOLT: "Lightning Bolt", BEND: "Bolt Bend"}
    monkeypatch.setattr(
        card_files, "files", lambda: [paths.REPO / rel for rel in named]
    )
    whole = card_scenarios.listing(named, sources("bend"), CARD_FILES)
    names = card_scenarios.card_scenarios_names()
    assert [entry.check for entry in names] == [
        *(entry.check for entry in whole),
        card_scenarios.LIBRARY_CHECK,
        card_scenarios.NAMES_CHECK,
        card_scenarios.DEFINITIONS_CHECK,
    ]
    assert not any(entry.digest for entry in names)
    # The listing with digests holds the same checks, and gives the last three none either, so that
    # Ignite hashes every card file into them.
    monkeypatch.setattr(card_scenarios, "card_names", lambda: named)
    monkeypatch.setattr(card_scenarios, "sources", lambda: sources("bend"))
    listed = card_scenarios.card_scenarios_list()
    assert [entry.check for entry in listed] == [entry.check for entry in names]
    assert not any(entry.digest for entry in listed[-3:])


def test_the_gate_checks_scenario_names_with_the_scenario_program_alone() -> None:
    """An edit to a card file, the rules library or the props can break the scenarios of a card
    that the change does not touch. The gate finds that without the unit tests of `vellum_cards`,
    which link every card again."""
    text = (paths.REPO / "ignite/checks/rust.toml").read_text()
    families = tomllib.loads(text)["family"]
    patterns = families["card-scenarios"]["gate_inputs"][card_scenarios.NAMES_CHECK]
    for path in (
        BOLT,
        "engine/crates/vellum_cards/src/library/mod.rs",
        "engine/crates/vellum_card_shared/src/props.rs",
    ):
        assert (paths.REPO / path).is_file()
        assert any(PurePosixPath(path).full_match(pattern) for pattern in patterns)
    forced = families["rust"]["gate_inputs"]
    assert not any(check.startswith("rust:vellum_cards_tests::") for check in forced)


def test_the_gate_runs_every_cards_definition_check_when_the_vocabulary_changes() -> (
    None
):
    """An edit to the card vocabulary can make a card malformed that the change does not touch,
    and the gate's Clippy checks only the packages a change edits."""
    text = (paths.REPO / "ignite/checks/rust.toml").read_text()
    family = tomllib.loads(text)["family"]["card-scenarios"]
    patterns = family["gate_inputs"][card_scenarios.DEFINITIONS_CHECK]
    for path in (
        BOLT,
        "engine/crates/vellum_card/src/check.rs",
        "engine/crates/vellum_card/src/check/scope/filters.rs",
        "data/card-store.tsv",
    ):
        assert (paths.REPO / path).is_file()
        assert any(PurePosixPath(path).full_match(pattern) for pattern in patterns)


def test_a_double_faced_card_is_found_by_its_front_face() -> None:
    assert card_scenarios.built_name("Front // Back", ["Front"]) == "Front"
    assert card_scenarios.built_name("Fire // Ice", ["Fire // Ice"]) == "Fire // Ice"
    assert card_scenarios.built_name("Gone", ["Front"]) is None


def test_card_scenarios_reports_each_cards_line() -> None:
    output = "\n".join(
        [
            json.dumps({"card": "Lightning Bolt", "outcome": "pass", "failures": []}),
            json.dumps(
                {
                    "card": "Bolt Bend",
                    "outcome": "fail",
                    "failures": ["Bolt Bend: a mutant survives every scenario: x"],
                }
            ),
            json.dumps(
                {
                    "card": card_scenarios.NAMES,
                    "outcome": "fail",
                    "failures": ["Oust: names Island Sanctuary", "Dread: names Oust"],
                }
            ),
        ]
    )
    asked: dict[str, str | None] = {
        "card-scenarios:a/b/bolt": "Lightning Bolt",
        "card-scenarios:a/b/bend": "Bolt Bend",
        "card-scenarios:a/b/missing": "Missing",
        "card-scenarios:a/b/unknown": None,
        **card_scenarios.CARDLESS,
    }
    results = card_scenarios.results(list(asked), asked, output)
    assert {r.check: r.outcome for r in results} == {
        "card-scenarios:a/b/bolt": "pass",
        "card-scenarios:a/b/bend": "fail",
        "card-scenarios:a/b/missing": "fail",
        "card-scenarios:a/b/unknown": "fail",
        # The binary printed no line for the rules library's check.
        card_scenarios.LIBRARY_CHECK: "fail",
        card_scenarios.NAMES_CHECK: "fail",
        # Nor for the definitions.
        card_scenarios.DEFINITIONS_CHECK: "fail",
    }
    assert "survives every scenario" in results[1].message
    said = "Oust: names Island Sanctuary\nDread: names Oust"
    assert {r.check: r.message for r in results}[card_scenarios.NAMES_CHECK] == said


def test_a_card_whose_paired_games_differ_fails_unless_it_is_listed() -> None:
    def line(card: str, differs: list[str]) -> str:
        said = {"card": card, "outcome": "fail" if differs else "pass"}
        return json.dumps({**said, "failures": [], "unproven": [], "differs": differs})

    asked: dict[str, str | None] = {
        "card-scenarios:a/b/new": "New",
        "card-scenarios:a/b/known": "Known",
        "card-scenarios:a/b/mended": "Mended",
    }
    output = "\n".join(
        [
            line("New", ["New: the boards differ"]),
            line("Known", ["Known: the boards differ"]),
            line("Mended", []),
        ]
    )
    results = card_scenarios.results(
        list(asked), asked, output, set(), {"a/b/known", "a/b/mended"}
    )
    assert [r.outcome for r in results] == ["fail", "pass", "fail"]
    assert results[0].message == "New: the boards differ"
    assert "remove its line" in results[2].message


def test_a_provisional_card_may_show_too_little_but_not_be_wrong() -> None:
    def line(card: str, failures: list[str], unproven: list[str]) -> str:
        said = {"card": card, "outcome": "fail"}
        return json.dumps({**said, "failures": failures, "unproven": unproven})

    asked: dict[str, str | None] = {
        "x:owes": "Owes",
        "x:wrong": "Wrong",
        "x:not": "Not",
    }
    output = "\n".join(
        [
            line("Owes", [], ["a mutant survives"]),
            line("Wrong", ["life 18, not 20"], ["a mutant survives"]),
            line("Not", [], ["a mutant survives"]),
        ]
    )
    results = card_scenarios.results(list(asked), asked, output, {"x:owes", "x:wrong"})
    assert [r.outcome for r in results] == ["pass", "fail", "fail"]
    assert results[1].message == "life 18, not 20\na mutant survives"


def test_card_scenarios_streams_results_before_subprocess_exits(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # A batch whose subprocess dies mid-run (for example, when one card hangs and Ignite kills
    # the batch) still keeps the verdicts of every card that already printed its line, and leaves
    # the remaining cards unreported so Ignite retries them instead of failing them.
    fake_bin = tmp_path / "vellum_scenario"
    fake_bin.write_text(
        f"#!{sys.executable}\n"
        "import json, sys\n"
        'assert sys.stdin.read().splitlines() == ["Lightning Bolt", "Bolt Bend"]\n'
        'print(json.dumps({"card": "Lightning Bolt", "outcome": "pass", "failures": [], "unproven": []}), flush=True)\n'
        "sys.exit(137)\n",
        encoding="utf-8",
    )
    fake_bin.chmod(0o755)
    results_file = tmp_path / "results.jsonl"
    monkeypatch.setenv("IGNITE_RESULTS", str(results_file))
    monkeypatch.setattr(card_scenarios, "binary", lambda: fake_bin)

    def named(files: Iterable[Path]) -> dict[str, str]:
        assert list(files) == [paths.REPO / BOLT, paths.REPO / BEND]
        return {BOLT: "Lightning Bolt", BEND: "Bolt Bend"}

    monkeypatch.setattr(card_scenarios, "card_names", named)
    checks = [
        "card-scenarios:cards_1993/lea/lightning_bolt",
        "card-scenarios:cards_2019_h1/war/bolt_bend",
    ]
    out = card_scenarios.card_scenarios_run(checks)
    assert [(r.check, r.outcome) for r in out] == [
        ("card-scenarios:cards_1993/lea/lightning_bolt", "pass")
    ]
    written = [json.loads(line) for line in results_file.read_text().splitlines()]
    assert written == [
        {"check": "card-scenarios:cards_1993/lea/lightning_bolt", "outcome": "pass"}
    ]


def test_card_scenarios_reads_results_that_follow_many_errors(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capfd: pytest.CaptureFixture[str]
) -> None:
    # A scenario that panics prints on the standard error. More of that than a pipe holds must
    # not stop the program before its next result, and is printed when the program fails.
    fake_bin = tmp_path / "vellum_scenario"
    fake_bin.write_text(
        f"#!{sys.executable}\n"
        "import json, sys\n"
        "sys.stdin.read()\n"
        'print("thread panicked\\n" * 100_000, file=sys.stderr, flush=True)\n'
        'print(json.dumps({"card": "Lightning Bolt", "outcome": "pass"}), flush=True)\n'
        "sys.exit(101)\n",
        encoding="utf-8",
    )
    fake_bin.chmod(0o755)
    monkeypatch.setenv("IGNITE_RESULTS", str(tmp_path / "results.jsonl"))
    monkeypatch.setattr(card_scenarios, "binary", lambda: fake_bin)
    monkeypatch.setattr(
        card_scenarios, "card_names", lambda _: {BOLT: "Lightning Bolt"}
    )
    check = "card-scenarios:cards_1993/lea/lightning_bolt"
    out = card_scenarios.card_scenarios_run([check])
    assert [(r.check, r.outcome) for r in out] == [(check, "pass")]
    assert "thread panicked" in capfd.readouterr().err


def test_card_scenarios_reports_missing_files_without_opening_the_store(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    def unexpected() -> Path:
        pytest.fail("no card was requested")

    monkeypatch.setattr(card_scenarios, "binary", unexpected)
    monkeypatch.setattr(card_scenarios, "card_names", unexpected)
    checks = ["card-scenarios:cards_1993/lea/absent", "card-scenarios:../a/b"]
    got = card_scenarios.card_scenarios_run(checks, emit=lambda _: None)
    assert [(result.check, result.outcome) for result in got] == [
        (check, "fail") for check in checks
    ]


def test_both_sides_clippy_share_their_units() -> None:
    # Cargo reuses a unit only under the same directory, settings and flags. When the client's
    # Clippy had its own, each landing that ran both checked the engine's crates twice.
    engine = rust.clippy_command(["-p", "vellum_rules"])
    client = rust.clippy_command(["-p", "vellum_rules"], client=True)
    assert engine == client


def test_clippy_rechecks_for_embedded_data_only_the_packages_that_compile_it_in() -> (
    None
):
    def package(name: str, *dependencies: str) -> rust.Package:
        directory = f"engine/crates/{name}"
        return rust.Package(name, directory, [], dependencies=dependencies)

    chosen = [
        package("vellum_kernel"),
        package("vellum_words"),
        package("vellum_messages"),
        package("vellum_protocol", "vellum_kernel"),
        package("vellum_session", "vellum_protocol", "vellum_messages"),
    ]
    readers = {
        pattern: [c.package for c in rust.clippy_list(chosen) if pattern in c.inputs]
        for pattern in (e.pattern for e in rust.EMBEDDED)
    }
    # Messages become Rust code, which the packages above them compile; the rest is text that
    # only its own package reads.
    assert readers == {
        "data/words/en-US/*.ftl": [
            "vellum_words",
            "vellum_messages",
            "vellum_session",
        ],
        "data/ui-timing.json": ["vellum_protocol"],
        "data/save-breaks.json": ["vellum_session"],
    }
    # An input of the product is one of every package's, which rebuilds them all.
    manifest = tomllib.loads((paths.REPO / "ignite/checks/rust.toml").read_text())
    assert not set(readers) & set(manifest["product"]["clippy"]["inputs"])
    # Each package named compiles the data in.
    crates = paths.ENGINE / "crates"
    for file, text in (
        ("vellum_words/src/bundle.rs", "data/words/en-US/"),
        ("vellum_messages/build.rs", "data/words/en-US"),
        (
            "vellum_protocol/src/script/timing/conventions.rs",
            "data/ui-timing.json",
        ),
        ("vellum_session/src/migrate.rs", "data/save-breaks.json"),
    ):
        assert text in (crates / file).read_text()


def test_module_commands_follow_locked_inputs(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from vellum_tools.ignite import modules
    from vellum_tools.modules import commands, graph, manifest, sync

    root: Path = tmp_path
    (root / "Cargo.toml").write_text("[workspace]\n")
    directory: Path = root / "modules"
    directory.mkdir()
    api = root / "engine/crates/vellum_module"
    api.mkdir(parents=True)
    (api / "Cargo.toml").write_text('[package]\nname = "vellum_module"\n')
    (directory / "clippy.toml").write_text("")
    for name in ("commander", "outside"):
        sync.scaffold(directory, name, ("rules",))
    (root / "data").mkdir()
    (root / "data/modules.json").write_text(
        '{"legacy_built_in":["commander"],"core":["commander"],"main_menu":[],"on_by_default":[],"switched_off":[]}'
    )
    items = manifest.discover(directory)
    inside = "vellum_module_commander_rules"
    outside = "vellum_module_outside_rules"
    packages = {
        inside: ["api", "testing"],
        outside: ["api"],
        "api": ["vellum_card_build"],
        "testing": [],
        "vellum_card_build": [],
    }
    lockfile = root / "Cargo.lock"
    lockfile.write_text(
        "".join(
            f'[[package]]\nname = "{name}"\nversion = "1"\ndependencies = {json.dumps(deps)}\n'
            for name, deps in packages.items()
        )
    )
    lock = graph.lock_packages(manifest.table(lockfile))
    old = graph.lock_packages(
        tomllib.loads(
            lockfile.read_text().replace(
                'name = "testing"\nversion = "1"', 'name = "testing"\nversion = "0"'
            )
        )
    )
    calls: list[list[str]] = []

    def spy(
        args: list[str], cwd: Path, env: dict[str, str]
    ) -> subprocess.CompletedProcess[str]:
        calls.append(args)
        module_id = args[-1].split("_")[2]
        artifact = root / f"modules/{module_id}/rules/Cargo.toml"
        output = "test result: ok. 1 passed;"
        if "--all-targets" in args:
            output = (
                json.dumps(
                    {"reason": "compiler-artifact", "manifest_path": str(artifact)}
                )
                + '\n{"reason":"build-finished","success":true}'
            )
        return subprocess.CompletedProcess(args, 0, output, "")

    check: Callable[..., None] = commands.check

    def record(
        root: Path,
        module_id: str,
        *,
        role_only: str,
        run_tests: bool,
        setup: commands.Setup | None,
    ) -> None:
        check(
            root,
            module_id,
            spy,
            role_only=role_only,
            run_tests=run_tests,
            setup=setup,
        )

    monkeypatch.setattr(commands, "check", record)
    source = "modules/outside/rules/src/lib.rs"
    api = "engine/crates/api/src/lib.rs"
    core = "engine/crates/testing/tests/case.rs"
    for changed, lint, tests in [
        ({source}, [outside], [outside]),
        ({source, "modules/registry/rules/Cargo.toml"}, [outside], [outside]),
        ({api}, [inside, outside], [inside]),
        ({source, api}, [inside, outside], [inside, outside]),
        ({core}, [inside], [inside]),
        ({"Cargo.lock"}, [inside], [inside]),
        ({"data/set-groups.json"}, [inside, outside], [inside]),
        ({"engine/crates/unrelated/src/lib.rs"}, [], []),
        ({"tools/src/vellum_tools/card_ingest/marker.py"}, [], []),
        ({"tools/src/vellum_tools/modules/commands.py"}, [inside, outside], [inside]),
        ({"tools/src/vellum_tools/ignite/rust.py"}, [inside, outside], [inside]),
        ({modules.FEATURES}, [inside, outside], [inside]),
        (None, [inside], [inside]),
    ]:
        calls.clear()
        selected = modules.select(
            root, items, changed, lock, old if changed == {"Cargo.lock"} else None
        )
        assert [entry.package for entry in selected] == lint
        for entry in selected:
            assert modules.run(root, entry.check).outcome == "pass"
        assert [cmd[-1] for cmd in calls if "--all-targets" in cmd] == lint
        assert [cmd[-1] for cmd in calls if cmd[1] == "test"] == tests
        assert all({"--locked", "--all-features"} <= set(cmd) for cmd in calls)
    with pytest.raises(modules.Incomplete, match="base Cargo.lock"):
        modules.select(root, items, {"Cargo.lock"}, lock)
    with pytest.raises(ValueError, match="expected one local package"):
        modules.select(root, items, {source}, {})


def test_core_commands_exclude_module_roots(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from vellum_tools.ignite import client_build

    modules = {
        "vellum_module_demo_rules",
        "vellum_module_demo_client",
        "vellum_module_registry_client",
        "vellum_module_registry_rules",
    }
    packages: set[str] = modules | {"engine_core", "client_core", "vellum_desktop"}
    (tmp_path / "Cargo.lock").write_text(
        "".join(f'[[package]]\nname = "{name}"\n' for name in sorted(packages))
    )
    (tmp_path / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["client/crates/client_core", "client/crates/vellum_desktop", "modules/*/rules", "modules/*/client"]\n'
    )
    monkeypatch.setattr(paths, "ENGINE", tmp_path / "engine")
    monkeypatch.setattr(paths, "CLIENT", tmp_path / "client")

    def roots(command: list[str]) -> set[str]:
        assert "--workspace" in command
        return packages - {
            command[i + 1] for i, arg in enumerate(command) if arg == "--exclude"
        }

    assert roots(rust.engine_scope()) == {"engine_core"}
    assert roots(client_build.shared_build()) == {"client_core", "vellum_desktop"}
    assert not modules.intersection(client_build.HEADLESS_BUILD)


def test_a_listed_card_may_show_too_little_without_a_line_but_not_be_wrong(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo = tmp_path / "tree"
    for rel in (BOLT, BEND, ROD):
        path = repo / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.touch()
    monkeypatch.setattr(paths, "REPO", repo)
    monkeypatch.setattr(card_files, "CARDS", repo / "engine/cards")
    named = {BOLT: "Lightning Bolt", BEND: "Bolt Bend", ROD: "Crystal Rod"}
    by_path = {repo / rel: name for rel, name in named.items()}
    monkeypatch.setattr(
        card_scenarios,
        "card_names",
        lambda files: {
            path.relative_to(repo).as_posix(): by_path[path] for path in files
        },
    )
    bolt, bend, rod = (card_scenarios.check_name(repo / rel) for rel in named)
    (repo / "data").mkdir()
    (repo / "data/unproven-cards.txt").write_text(
        "".join(f"{card_scenarios.listed_name(check)}\n" for check in (bolt, bend)),
        encoding="utf-8",
    )
    program = tmp_path / "vellum_scenario"
    program.write_text(
        f"#!{sys.executable}\n"
        "import json, sys\n"
        "for name in sys.stdin.read().splitlines():\n"
        "    failures = ['life 18, not 20'] if name == 'Bolt Bend' else []\n"
        "    print(json.dumps(dict(card=name, outcome='fail', failures=failures,\n"
        "                          unproven=['a mutant survives'])))\n",
        encoding="utf-8",
    )
    program.chmod(0o755)
    monkeypatch.setattr(card_scenarios, "binary", lambda: program)

    results = card_scenarios.card_scenarios_run([bolt, bend, rod], emit=lambda _: None)
    assert {r.check: r.outcome for r in results} == {
        bolt: "pass",
        bend: "fail",
        rod: "fail",
    }


def test_adding_a_card_to_the_unproven_list_changes_only_its_digest() -> None:
    named: dict[str, str | None] = {BOLT: "Lightning Bolt", BEND: "Bolt Bend"}
    before = card_scenarios.listing(named, sources("bend"), CARD_FILES)
    listed = card_scenarios.listed_name(before[1].check)
    after = card_scenarios.listing(named, sources("bend"), CARD_FILES, {listed})
    assert before[0] == after[0]
    assert before[1].inputs == after[1].inputs
    assert before[1].digest != after[1].digest
