"""The shared script and native app check declarations, and the script adapter."""

from __future__ import annotations

import fnmatch
import functools
import hashlib
import json
import subprocess
import sys
import tomllib
from collections.abc import Callable
from pathlib import Path
from types import SimpleNamespace
from typing import Any

import pytest

from vellum_tools import android_sdk, card_files, card_store, paths
from vellum_tools.client import recovery_smoke
from vellum_tools.ignite import native_app
from vellum_tools.ignite import script as adapter

MANIFEST: Path = paths.REPO / "ignite" / "checks" / "script.toml"
FORBIDDEN: list[str] = [
    name
    for name in (
        "tokens lanes step_runner selection rust_fit python_fit runlog runstore verdicts budget "
        "hang flaky bisect slow_ci sweep nightly warm caches incidents deadline clock "
        "check_value checks"
    ).split()
]


def test_the_manifest_declares_the_families_and_their_products() -> None:
    families = tomllib.loads(MANIFEST.read_text())["family"]
    assert set(families) == {"script", adapter.FIXTURE_FAMILY, *native_app.CHECKS}
    script = families["script"]
    assert script["needs"] == ["engine-cli", "python-env"]
    fixtures = families[adapter.FIXTURE_FAMILY]
    assert fixtures["needs"] == script["needs"]
    assert fixtures["list_needs"] == ["python-env"]
    assert fixtures["listing_ignores_comments"]
    assert fixtures["digest_inputs"] == [adapter.FIXTURES, "engine/cards/*/*/*.rs"]
    assert adapter.FIXTURES not in script["inputs"]
    assert adapter.FIXTURES not in fixtures["inputs"]
    for name, family in families.items():
        assert family["adapter"] == "jsonl"
        assert family["kind"] == "regression"
        module = (
            "script" if name in {"script", adapter.FIXTURE_FAMILY} else "native_app"
        )
        assert family["list"].endswith(f"vellum_tools.ignite.{module} list {name}")
        assert family["run"].endswith(
            f"vellum_tools.ignite.{module} run {name} {{checks}}"
        )
        assert family["inputs"]
    assert families["native-app"]["platforms"] == ["macos", "windows"]
    assert families["client-windows-smoke"]["platforms"] == ["linux"]
    assert families["client-windows-smoke"]["defer_platforms"] == ["linux"]
    assert families["client-windows-smoke"]["needs"] == [
        "python-env",
        "client-windows-build",
    ]
    assert families["native-ios"]["platforms"] == ["macos"]
    assert families["native-android"]["platforms"] == {"any_of": ["macos", "linux"]}
    # A moment's check reads the engine only through its digest.
    assert not any(p.startswith("engine/") for p in script["inputs"])


def test_native_app_lists_three_individually_selectable_smokes(
    capsys: pytest.CaptureFixture[str],
) -> None:
    assert native_app.main(["list", "native-app"]) == 0
    assert [json.loads(line) for line in capsys.readouterr().out.splitlines()] == [
        {"check": "native-app:smoke"},
        {"check": "native-app:recovery-reload"},
        {"check": "native-app:frame-hang"},
    ]
    assert native_app.main(["run", "native-app"]) == 2
    assert native_app.main(["run", "native-swap", "native-app:frame-hang"]) == 2


@pytest.mark.parametrize(
    ("variants", "fail_reload"),
    [
        (("smoke",), False),
        (("recovery-reload",), False),
        (("frame-hang",), False),
        (("recovery-reload", "frame-hang"), True),
    ],
)
def test_native_app_runs_only_requested_smokes_and_shares_the_recovery_build(
    variants: tuple[str, ...],
    fail_reload: bool,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    results = tmp_path / "results.jsonl"
    monkeypatch.setenv("IGNITE_RESULTS", str(results))
    calls: list[str] = []
    library_path: Path = tmp_path / recovery_smoke.LIBRARY_NAME

    def smoke(*, no_build: bool) -> int:
        # The `client` product the family needs has built the binary already.
        assert no_build
        calls.append("smoke")
        return 0

    def build() -> Path:
        calls.append("build")
        return library_path

    def recover(*, frame_hang: bool, library: Path) -> int:
        assert library == library_path
        calls.append("frame-hang" if frame_hang else "recovery-reload")
        return int(fail_reload and not frame_hang)

    monkeypatch.setattr(native_app.app, "smoke", smoke)
    monkeypatch.setattr(recovery_smoke, "build_recovery_smoke", build)
    monkeypatch.setattr(recovery_smoke, "smoke_recovery_reload", recover)
    assert native_app.main(
        ["run", "native-app", *(f"native-app:{variant}" for variant in variants)]
    ) == int(fail_reload)
    assert calls == (["build"] if variants != ("smoke",) else []) + list(variants)
    assert [(line["check"], line["outcome"]) for line in results_of(results)] == [
        (
            f"native-app:{variant}",
            "fail" if fail_reload and variant == "recovery-reload" else "pass",
        )
        for variant in variants
    ]


@pytest.mark.parametrize("host_build_fails", [True, False])
def test_native_app_reports_recovery_build_failure_for_each_requested_check(
    host_build_fails: bool, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    results = tmp_path / "results.jsonl"
    monkeypatch.setenv("IGNITE_RESULTS", str(results))
    cargo_commands: list[str] = []

    def cargo(command: list[str], **kwargs: Any) -> subprocess.CompletedProcess[str]:
        assert command[0] == "cargo"
        cargo_commands.append(command[1])
        if host_build_fails:
            raise subprocess.CalledProcessError(101, command)
        return subprocess.CompletedProcess[str](command, 0, stdout="")

    monkeypatch.setattr(recovery_smoke.subprocess, "run", cargo)
    checks = ["native-app:recovery-reload", "native-app:frame-hang"]
    assert native_app.main(["run", "native-app", *checks]) == 1
    assert cargo_commands == (["build"] if host_build_fails else ["build", "build"])
    message = "vellum_desktop" if host_build_fails else recovery_smoke.LIBRARY_NAME
    reports = results_of(results)
    assert [(line["check"], line["outcome"]) for line in reports] == [
        (check, "fail") for check in checks
    ]
    assert all(message in line["message"] for line in reports)


def covered(path: str, patterns: list[str]) -> bool:
    """Whether a manifest path pattern in `patterns` names `path` or a folder holding it."""
    return any(fnmatch.fnmatch(path, p) or path.startswith(p + "/") for p in patterns)


@functools.cache
def built_from() -> frozenset[str]:
    """The directories, from the repository's root, of the engine packages `engine-cli` builds:
    each `crate-lib:` input of the product and the packages it depends on, development
    dependencies left out, as Ignite resolves `crate-lib:` (docs/ignite.md, "Declaring a
    family")."""
    out = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline"],
        cwd=paths.REPO / "engine",
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    packages = json.loads(out)["packages"]
    root = paths.REPO.resolve()
    folder = {
        p["name"]: Path(p["manifest_path"])
        .parent.resolve()
        .relative_to(root)
        .as_posix()
        for p in packages
    }
    by_folder = {Path(p["manifest_path"]).parent.resolve(): p["name"] for p in packages}
    deps = {
        p["name"]: [
            by_folder[Path(d["path"]).resolve()]
            for d in p["dependencies"]
            if d.get("path") and d["kind"] != "dev"
        ]
        for p in packages
    }
    rust = tomllib.loads((MANIFEST.parent / "rust.toml").read_text())
    todo = [
        p.removeprefix("crate-lib:")
        for p in rust["product"]["engine-cli"]["inputs"]
        if p.startswith("crate-lib:")
    ]
    seen: set[str] = set()
    while todo:
        name = todo.pop()
        if name not in seen:
            seen.add(name)
            todo.extend(deps[name])
    return frozenset(folder[name] for name in seen)


def reaches(path: str) -> str | None:
    """How an edit to `path` reaches the `script` family's moment checks: `"inputs"` when it is
    in the family's own inputs or its Python environment, which every check hashes whole;
    `"digest"` when only through `digest_inputs`, so the family is listed again and only the
    moments whose play changed run; or `None` when the gate leaves the family out of scope.
    `engine-cli`' own inputs are the same crates and data files as `digest_inputs`, which the
    first test checks."""
    script = tomllib.loads(MANIFEST.read_text())["family"]["script"]
    python = tomllib.loads((MANIFEST.parent / "python.toml").read_text())
    if covered(path, script["inputs"] + python["product"]["python-env"]["inputs"]):
        return "inputs"
    digested = [p for p in script["digest_inputs"] if not p.startswith("crate")]
    library = not any(
        path.startswith(f"{folder}/{part}/")
        for folder in built_from()
        for part in ("tests", "benches", "examples")
    )
    if covered(path, digested) or (library and covered(path, sorted(built_from()))):
        return "digest"
    # A crate pattern also reads its workspace's manifest and lock file.
    if path in ("Cargo.toml", "Cargo.lock"):
        return "digest"
    return None


def test_digest_inputs_name_what_engine_cli_is_built_from() -> None:
    """A moment's check hashes its products' inputs less what `digest_inputs` names, so every
    input of `engine-cli` must be named there too, or an edit to it would give every moment's
    check a new key. Naming the product's crates, not `engine/**`, keeps an edit to a package
    the build never reads out of the family's scope."""
    script = tomllib.loads(MANIFEST.read_text())["family"]["script"]
    rust = tomllib.loads((MANIFEST.parent / "rust.toml").read_text())
    digested = script["digest_inputs"]
    for pattern in rust["product"]["engine-cli"]["inputs"]:
        assert pattern in digested or reaches(pattern) == "digest", pattern
    assert "engine/**" not in digested


def test_a_client_ignite_or_docs_change_reaches_no_script_check() -> None:
    for path in [
        "client/crates/vellum_client/src/lib.rs",
        "ignite/crates/ignite_core/src/lib.rs",
        "ignite/checks/rust.toml",
        "docs/ignite.md",
        "tools/src/vellum_tools/client/app.py",
        "data/client/input.json",
        "engine/AGENTS.md",
        "engine/crates/vellum_bench/src/lib.rs",
        "engine/crates/vellum_rules/tests/rules.rs",
    ]:
        assert reaches(path) is None, path


def test_a_card_file_edit_reaches_moment_checks_only_through_their_digests() -> None:
    """A card file is in its set's crate, which `vellum_cards` depends on. Editing it lists the
    family again, and a moment whose play it did not change keeps its digest and so its result
    (`test_an_engine_edit_that_changes_no_play_keeps_every_checks_line`): only the edited card's
    moments run, and any other card's moment whose play the edit changed."""
    for path in [
        "engine/cards/cards_2018/dom/damping_sphere.rs",
        "engine/cards/cards_2018/build.rs",
    ]:
        assert reaches(path) == "digest", path


def test_an_engine_crate_or_data_edit_relists_every_moment() -> None:
    for path in [
        "engine/crates/vellum_rules/src/lib.rs",
        "engine/crates/vellum_kernel/src/lib.rs",
        "engine/crates/vellum_card/src/lib.rs",
        "engine/crates/vellum_card_text/src/lib.rs",
        "engine/crates/vellum_session/src/lib.rs",
        "engine/crates/vellum_scenario/src/lib.rs",
        "engine/crates/vellum_cli/src/lib.rs",
        "Cargo.toml",
        "engine/.cargo/config.toml",
        "data/card-store.tsv",
        "data/words/en/cards.ftl",
        "docs/sample-decks/legacy-jeskai-control.txt",
    ]:
        assert reaches(path) == "digest", path
    assert reaches("tools/src/vellum_tools/ignite/script.py") == "inputs"


def test_the_adapter_imports_no_orchestration_module() -> None:
    source = (Path(adapter.__file__)).read_text()
    for name in FORBIDDEN:
        assert f"from . import {name}" not in source
        assert f"vellum_tools.{name}" not in source.replace("vellum_tools.ignite", "")


def test_slugs_follow_the_checker() -> None:
    assert adapter.slug("Currency Converter") == "currency-converter"
    assert adapter.slug("Jace, Vryn's Prodigy") == "jace-vryns-prodigy"
    assert adapter.slug("Dandân") == "dandn"


def card(name: str, cost: str = "") -> str:
    return (
        "// Generated from the card store by `just card header`.\n"
        f"//! {name}{' ' + cost if cost else ''}\n//! Creature\n"
        "// End of the generated card header.\n"
    )


CHECKER = """\
import os
import sys
from pathlib import Path

if sys.argv[1] == 'specs-check':
    assert sys.argv[2] == '--digests'
    for card in sys.argv[3:] or ['alpha', 'beta']:
        print(f'ok    {card} / start  (Start)')
        # What a moment's play produced; a test changes it through the environment.
        played = os.environ.get('PLAYED_' + card.upper().replace('-', '_'), '0')
        for seat in ('yours', 'theirs'):
            print(f'digest {card} / start / {seat} {played}{len(seat):015x}')
        # A candidate whose play panicked, which a test asks for through the environment.
        if os.environ.get('PANIC_' + card.upper()):
            print(f'digest {card} / probe / yours 00000000000000ff')
            print(f'panic {card} / probe / yours thread panicked:   bad view')
        # A command a test stops once this card has played.
        print(f'played {card}', flush=True)
        if os.environ.get('STOP_AFTER') == card:
            sys.exit(2)
    print('2 moments, 0 candidates skipped')
elif sys.argv[1] == 'script-check':
    with Path(os.environ['VELLUM_CHECK_RESULTS']).open('a') as out:
        if all(name.startswith('fixtures/') for name in sys.argv[3:]):
            import json
            rows = json.loads(Path(sys.argv[2]).read_text())['fixtures']
            assert {row['name'] for row in rows} == {
                name.removeprefix('fixtures/').rsplit('/', 1)[0] for name in sys.argv[3:]
            }
            for name in sys.argv[3:]:
                print(json.dumps({'check': 'script:' + name, 'outcome': 'pass'}), file=out)
            sys.exit(0)
        print('{"check":"script:alpha/start/yours","outcome":"pass","seconds":0.1}', file=out)
        print('{"check":"script:beta/start/yours","outcome":"fail","seconds":0.2}', file=out)
    print('FAILED: script:beta/start/yours')
    print('    thread panicked: boom')
    sys.exit(1)
"""


def store_cards(root: Path, *names: str) -> None:
    card_store.write(
        root / "data/card-store.tsv",
        [
            card_store.line("card", name, {"name": name, "first_set": "set"})
            for name in names
        ],
    )


def repository(root: Path) -> None:
    cards = root / "engine" / "cards" / "cards_1" / "set"
    cards.mkdir(parents=True)
    (cards / "alpha.rs").write_text(card("Alpha", "{U}"))
    (cards / "beta.rs").write_text(card("Beta"))
    (root / "data" / "client").mkdir(parents=True)
    (root / "data/client/fixtures.json").write_text(
        json.dumps(
            {
                "fixtures": [
                    {"name": "opening"},
                    {"name": "second", "until": "first target decision for seat 1"},
                ]
            }
        )
    )
    store_cards(root, "Alpha", "Beta")
    binary = adapter.binary(root)
    binary.parent.mkdir(parents=True)
    binary.write_text(CHECKER)


@pytest.fixture
def repo(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    monkeypatch.delenv("CARGO_TARGET_DIR", raising=False)
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    repository(tmp_path)
    binary: str = str(adapter.binary(tmp_path))
    popen: Callable[..., subprocess.Popen[Any]] = subprocess.Popen

    def launch(command: list[str], **kwargs: Any) -> subprocess.Popen[Any]:
        if command[0] == binary:
            command = [sys.executable, *command]
        return popen(command, **kwargs)

    # `subprocess.run` starts its process through `Popen` too.
    monkeypatch.setattr(subprocess, "Popen", launch)
    return tmp_path


def test_a_card_asked_for_lists_its_checks_with_their_digests(repo: Path) -> None:
    listed = adapter.script_checks(repo, ["Alpha"])
    assert listed == [
        {"check": "script:alpha/start/yours", "digest": "0000000000000005"},
        {"check": "script:alpha/start/theirs", "digest": "0000000000000006"},
    ]


def test_an_engine_edit_that_changes_no_play_keeps_every_checks_line(
    repo: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A check's key is its family's inputs, its own inputs and its digest. An edit to the
    engine and a card that leaves every moment's play as it was lists the same lines, so no
    moment's check reruns; one that changes a moment's play changes only that moment's
    digests."""
    before = adapter.script_checks(repo, [])
    rules = repo / "engine/crates/vellum_rules/src/lib.rs"
    rules.parent.mkdir(parents=True)
    rules.write_text("pub fn resolve() {}\n")
    beta = repo / "engine/cards/cards_1/set/beta.rs"
    beta.write_text(beta.read_text() + "const X: u8 = 1;\n")
    assert adapter.script_checks(repo, []) == before

    # The checker models the changed build with an environment variable.
    adapter.binary(repo).write_text(CHECKER + "\n# changed build\n")
    monkeypatch.setenv("PLAYED_BETA", "1")
    after = adapter.script_checks(repo, [])
    changed = [c["check"] for c, b in zip(after, before, strict=True) if c != b]
    assert changed == ["script:beta/start/yours", "script:beta/start/theirs"]


def test_full_inventory_reuses_store_lookups_until_the_paths_or_store_change(
    repo: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    calls: list[Path] = []
    resolve: Callable[
        [Path, card_store.Store, dict[str, tuple[str, ...]]],
        tuple[str, card_store.Json] | None,
    ] = card_files.record_of

    def record_of(
        path: Path, store: card_store.Store, modules: dict[str, tuple[str, ...]]
    ) -> tuple[str, card_store.Json] | None:
        calls.append(path)
        return resolve(path, store, modules)

    monkeypatch.setattr(card_files, "record_of", record_of)
    assert adapter.every_card(repo) == ["alpha", "beta"]
    assert len(calls) == 2
    calls.clear()
    assert adapter.every_card(repo) == ["alpha", "beta"]
    assert calls == []

    (repo / "engine/cards/cards_1/set/beta.rs").unlink()
    assert adapter.every_card(repo) == ["alpha"]
    assert len(calls) == 1
    # The path stays put when the store changes a card's spelling.
    store_cards(repo, "Álpha")
    assert adapter.every_card(repo) == ["lpha"]
    assert len(calls) == 2


def test_a_split_card_slug_maps_to_its_card_file(repo: Path) -> None:
    folder = repo / "engine/cards/cards_1/set"
    (folder / "fire_ice.rs").write_text(card("Fire", "{1}{R}"))
    alpha = folder / "alpha.rs"
    alpha.write_text(alpha.read_text() + "const OTHER: &str = Card::FireIce;\n")

    assert [c["check"] for c in adapter.script_checks(repo, ["Fire // Ice"])] == [
        "script:fire-ice/start/yours",
        "script:fire-ice/start/theirs",
    ]
    files = adapter.card_files(repo)
    assert adapter.used_files(repo, "alpha", files) == [
        "engine/cards/cards_1/set/alpha.rs",
        "engine/cards/cards_1/set/fire_ice.rs",
    ]


@pytest.mark.parametrize("grant", ["1", "4"])
def test_listing_and_fixture_verification_pass_the_grant(
    repo: Path, monkeypatch: pytest.MonkeyPatch, grant: str
) -> None:
    monkeypatch.setenv("IGNITE_CORES", grant)
    adapter.binary(repo).write_text(
        f"import os\nassert os.environ['IGNITE_CORES'] == {grant!r}\n" + CHECKER
    )
    assert [c["check"] for c in adapter.script_checks(repo, [])] == [
        f"script:{card}/start/{seat}"
        for card in ("alpha", "beta")
        for seat in ("yours", "theirs")
    ]
    results = repo / "results.jsonl"
    names = [check["check"] for check in adapter.fixture_checks(repo)]
    adapter.run_script(names, repo, results, adapter.FIXTURE_FAMILY)
    assert results_of(results) == [{"check": name, "outcome": "pass"} for name in names]


def test_only_live_edited_modules_play_in_a_scoped_gate(
    repo: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.chdir(repo)
    paths = [
        "engine/cards/cards_1/set/alpha.rs",
        "engine/cards/cards_1/set/fire_ice.rs",
    ]
    (repo / paths[1]).write_text(card("Fire", "{1}{R}"))
    store_cards(repo, "Alpha", "Fire // Ice", "Beta")
    monkeypatch.setenv("IGNITE_GATE_PATHS", json.dumps(paths))
    assert adapter.main(["list", "script"]) == 0
    actual = [json.loads(line) for line in capsys.readouterr().out.splitlines()]
    assert actual == adapter.script_checks(repo, ["Alpha", "Fire // Ice"])
    # The gate can name cards beside the ones the change edits.
    assert adapter.main(["list", "script", "alpha", "beta"]) == 0
    actual = [json.loads(line) for line in capsys.readouterr().out.splitlines()]
    assert actual == adapter.script_checks(repo, ["Alpha", "Fire // Ice", "Beta"])
    monkeypatch.setenv("IGNITE_GATE_PATHS", "[]")
    assert adapter.main(["list", "script"]) == 0
    assert capsys.readouterr().out == ""
    for invalid in (
        "null",
        '["../alpha.rs"]',
        '["engine/cards/cards_1/set/missing.rs"]',
    ):
        monkeypatch.setenv("IGNITE_GATE_PATHS", invalid)
        with pytest.raises(ValueError):
            adapter.main(["list", "script"])
    monkeypatch.delenv("IGNITE_GATE_PATHS")
    assert adapter.main(["list", "script"]) == 0
    assert "script:beta/" in capsys.readouterr().out


def test_an_unknown_card_is_an_error(repo: Path) -> None:
    with pytest.raises(ValueError):
        adapter.script_checks(repo, ["gamma"])


def test_run_reports_each_result_with_the_panic_of_a_failure(repo: Path) -> None:
    results = repo / "results.jsonl"
    adapter.run_script(
        ["script:alpha/start/yours", "script:beta/start/yours"],
        repo,
        results,
    )
    lines = [json.loads(line) for line in results.read_text().splitlines()]
    assert lines == [
        {"check": "script:alpha/start/yours", "outcome": "pass"},
        {
            "check": "script:beta/start/yours",
            "outcome": "fail",
            "message": "thread panicked: boom",
        },
    ]


def results_of(path: Path) -> list[dict[str, Any]]:
    return [json.loads(line) for line in path.read_text().splitlines()]


def test_run_answers_moment_checks_from_the_listing(
    repo: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The listing played every moment in the build the checks run, so a moment's check takes
    the verdict of its listing's play. The fake `script-check` fails `beta` if called.
    """
    monkeypatch.setenv("PANIC_ALPHA", "1")
    listed = [c["check"] for c in adapter.script_checks(repo, [])]
    assert "script:alpha/probe/yours" in listed
    results = repo / "results.jsonl"
    adapter.run_script(
        [
            "script:alpha/probe/yours",
            "script:beta/start/yours",
        ],
        repo,
        results,
    )
    assert results_of(results) == [
        {
            "check": "script:alpha/probe/yours",
            "outcome": "fail",
            "message": "thread panicked: bad view",
        },
        {"check": "script:beta/start/yours", "outcome": "pass"},
    ]


@pytest.mark.parametrize("change", ["binary", "data"])
def test_a_listing_kept_with_another_build_or_data_answers_nothing(
    repo: Path, change: str
) -> None:
    """A rebuilt `vellum_cli`, or a changed data file it reads at run time, may play
    differently, so the checks run `script-check` again."""
    adapter.script_checks(repo, ["beta"])
    results = repo / "results.jsonl"
    names = ["script:beta/start/yours"]
    adapter.run_script(names, repo, results)
    assert results_of(results)[0]["outcome"] == "pass"
    if change == "binary":
        built = adapter.binary(repo)
        built.write_text(built.read_text() + "\n")
    else:
        words = repo / "data/words/en-US/game.ftl"
        words.parent.mkdir(parents=True)
        words.write_text("pass = Pass\n")
    adapter.run_script(names, repo, results)
    assert results_of(results)[-1]["outcome"] == "fail"


def test_a_check_plays_with_ignites_copy_and_keeps_its_listing_afterwards(
    repo: Path, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    live = adapter.binary(repo)
    copy = tmp_path / "snapshot" / live.relative_to(repo)
    monkeypatch.setenv("IGNITE_PROGRAMS", str(tmp_path / "snapshot"))
    assert adapter.binary(repo) == live, "a product without this program has no copy"
    copy.parent.mkdir(parents=True)
    copy.write_text(live.read_text())
    assert adapter.binary(repo) == copy
    monkeypatch.delenv("IGNITE_PROGRAMS")
    adapter.script_checks(repo, [])
    adapter.script_checks(repo, ["alpha"])
    monkeypatch.setenv("IGNITE_PROGRAMS", str(tmp_path / "snapshot"))
    live.write_text("replaced")
    results = repo / "results.jsonl"
    adapter.run_script(["script:beta/start/yours"], repo, results)
    assert results_of(results) == [
        {"check": "script:beta/start/yours", "outcome": "pass"}
    ]


def test_runtime_data_is_the_paths_digest_inputs_name() -> None:
    """A kept listing is valid while the binary and the data files it reads are unchanged:
    the digest inputs cover those data files, the crates and their Cargo configuration.
    """
    script = tomllib.loads(MANIFEST.read_text())["family"]["script"]
    named = [p.removesuffix("/**") for p in script["digest_inputs"] if ":" not in p]
    assert sorted(named) == sorted((*adapter.RUNTIME_DATA, "engine/.cargo/config.toml"))


def test_android_uses_the_pinned_windows_tools(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    sdk = tmp_path / "Android SDK"
    monkeypatch.setattr(android_sdk, "sys", SimpleNamespace(platform="win32"))
    monkeypatch.setenv("ANDROID_HOME", str(sdk))
    monkeypatch.setenv("NDK_HOME", str(sdk / "ndk" / "other"))
    env = android_sdk.ndk_env()
    tools = sdk / "ndk/28.2.13676358/toolchains/llvm/prebuilt/windows-x86_64/bin"
    assert Path(env["CC_aarch64_linux_android"]) == tools / "clang.exe"
    assert Path(env["AR_aarch64_linux_android"]) == tools / "llvm-ar.exe"
    assert env["CFLAGS_aarch64_linux_android"] == "--target=aarch64-linux-android24"


def test_a_card_whose_scenarios_use_another_card_lists_that_cards_file_too(
    repo: Path,
) -> None:
    alpha = repo / "engine/cards/cards_1/set/alpha.rs"
    alpha.write_text(
        alpha.read_text() + 'Scenario::new("steals").hand(P1, &[Card::Beta]);\n'
    )
    files = adapter.card_files(repo)
    assert adapter.used_files(repo, "alpha", files) == [
        "engine/cards/cards_1/set/alpha.rs",
        "engine/cards/cards_1/set/beta.rs",
    ]
    # Beta's checks do not read Alpha's file.
    assert adapter.used_files(repo, "beta", files) == [
        "engine/cards/cards_1/set/beta.rs"
    ]


def test_a_card_named_by_its_spelled_out_name_or_through_another_card_is_read(
    repo: Path,
) -> None:
    folder = repo / "engine/cards/cards_1/set"
    (folder / "gamma.rs").write_text(
        card("Gamma") + "const FOUND: &str = names::DELTA;\n"
    )
    (folder / "delta.rs").write_text(card("Delta"))
    (folder / "omega.rs").write_text(card("Omega"))
    # Beta's scenarios name Omega, which Alpha's scenarios never play.
    beta = folder / "beta.rs"
    beta.write_text(
        beta.read_text()
        + 'pub mod scenarios {\n  Scenario::new("x").hand(P0, &[Card::Omega]);\n}\n'
    )
    alpha = folder / "alpha.rs"
    alpha.write_text(
        alpha.read_text()
        + 'Scenario::new("Alpha meets Beta").hand(P1, &["Beta", Token::Gamma]);\n'
    )
    assert adapter.used_files(repo, "alpha", adapter.card_files(repo)) == [
        f"engine/cards/cards_1/set/{name}.rs"
        for name in ("alpha", "beta", "delta", "gamma")
    ]


def test_card_references_match_names_variants_and_constants() -> None:
    assert adapter.letters("Jace, Vryn's Prodigy") == adapter.letters(
        "JaceVrynsProdigy"
    )
    assert adapter.letters("MANA_CRYPT") == adapter.letters("Mana Crypt")


def test_fixture_listing_uses_the_checkout_without_the_cli(
    repo: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    monkeypatch.chdir(repo)
    adapter.binary(repo).unlink()
    assert adapter.main(["list", adapter.FIXTURE_FAMILY]) == 0
    checks = [json.loads(line) for line in capsys.readouterr().out.splitlines()]
    assert [row["check"] for row in checks] == [
        "script-fixtures:fixtures/opening/yours",
        "script-fixtures:fixtures/second/theirs",
    ]
    assert all(row["inputs"] == [adapter.CARDS] and row["digest"] for row in checks)


def test_a_comment_edit_leaves_the_fixture_listing_alone(repo: Path) -> None:
    """What lets the manifest say `listing_ignores_comments` of `script-fixtures`."""
    before = adapter.fixture_checks(repo)
    for file in (repo / adapter.CARDS).rglob("*.rs"):
        file.write_text("// Meld, tokens, include\n" + file.read_text())
    assert adapter.fixture_checks(repo) == before


def test_fixture_rechecks_use_card_inputs_on_the_new_tip(
    repo: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    definitions: Path = repo / adapter.FIXTURES
    definitions.write_text(
        json.dumps(
            {
                "fixtures": [
                    {
                        "name": "fixed",
                        "decks": ["starter", "starter"],
                        "agents": ["first", "first"],
                        "seed": 1,
                    },
                    {
                        "name": "fuzz",
                        "decks": ["starter", "fuzz:2"],
                        "agents": ["first", "first"],
                        "seed": 1,
                    },
                    {"name": "board", "board": "scripted"},
                ]
            }
        )
    )
    decks = repo / adapter.DECKS
    decks.parent.mkdir(parents=True)
    decks.write_text("""
        "starter" => Some(NamedDeck { list: STARTER, shared: false, sideboard: &[], commanders: &[], }),
        pub const STARTER: &[(u8, &str)] = &[(4, names::ALPHA), (2, names::GAMMA),];
        """)
    (repo / adapter.SET_GROUPS).write_text(
        json.dumps({"groups": [{"crate": "cards_1", "sets": ["set"]}]})
    )
    card_store.write(
        repo / adapter.STORE,
        [
            card_store.line(
                "card",
                name,
                {"name": name, "first_set": "set", "faces": [{"name": name}]},
            )
            for name in ("Alpha", "Beta", "Gamma")
        ],
    )
    alpha = "engine/cards/cards_1/set/alpha.rs"
    beta = "engine/cards/cards_1/set/beta.rs"
    gamma = "engine/cards/cards_1/set/gamma.rs"
    (repo / gamma).write_text(card("Gamma"))
    rule: str = "engine/crates/vellum_rules/src/lib.rs"
    (repo / rule).parent.mkdir(parents=True)
    (repo / rule).write_text("base rules")

    def keys(*, whole_definitions: bool = False) -> dict[str, tuple[str | None, str]]:
        result = {}
        for check in adapter.fixture_checks(repo):
            paths = {repo / rule}
            if whole_definitions:
                paths.add(definitions)
            for path in map(repo.joinpath, check["inputs"]):
                paths.update(path.rglob("*.rs") if path.is_dir() else [path])
            content = hashlib.sha256()
            for path in sorted(p for p in paths if p.is_file()):
                content.update(path.relative_to(repo).as_posix().encode())
                content.update(path.read_bytes())
            result[check["check"]] = (check.get("digest"), content.hexdigest())
        return result

    fixed, fuzz, board = (
        f"script-fixtures:fixtures/{name}/yours" for name in ("fixed", "fuzz", "board")
    )
    checks = {c["check"]: c for c in adapter.fixture_checks(repo)}
    assert checks[fixed]["inputs"] == [alpha, gamma]
    assert all(checks[name]["inputs"] == [adapter.CARDS] for name in (fuzz, board))
    assert all("digest" in check for check in checks.values())

    def unexpected_scan(*_args: Any) -> dict[str, tuple[str, ...]]:
        pytest.fail("fixture discovery rebuilt the store spelling inventory")

    # A new discovery request shares the spellings, while evaluating the live cards.
    with monkeypatch.context() as patch:
        patch.setattr(card_files, "names_by_module", unexpected_scan)
        assert {c["check"]: c for c in adapter.fixture_checks(repo)} == checks

    base = keys()
    (repo / beta).write_text(card("Beta", "{1}"))
    tip = keys()
    assert {name for name in tip if tip[name] != base[name]} == {fuzz, board}
    # The fixed fixture can reuse its verdict on the new tip. The fuzz fixture still runs.
    results = repo / "results.jsonl"
    adapter.run_script([fixed, fuzz], repo, results, adapter.FIXTURE_FAMILY)
    expected = results_of(results)
    results.unlink()
    adapter.run_script([fuzz], repo, results, adapter.FIXTURE_FAMILY)
    assert [expected[0], *results_of(results)] == expected

    for changed in (alpha, gamma, rule):
        path = repo / changed
        before = path.read_text()
        path.write_text(before + "\n")
        assert set(name for name, key in keys().items() if key != tip[name]) == set(tip)
        path.write_text(before)

    # A miss among the selected checks requests the engine CLI once for that batch.
    old_keys = keys(whole_definitions=True)
    rows = adapter.fixture_definitions(repo)
    rows[1]["seed"] = 2
    definitions.write_text(json.dumps({"fixtures": rows}))
    old_tip = keys(whole_definitions=True)
    current = keys()
    untouched = (fixed, board)
    assert any(
        old_tip[name] != old_keys[name] for name in untouched
    )  # Before: one build.
    assert all(current[name] == tip[name] for name in untouched)  # After: no build.
    assert [name for name in current if current[name] != tip[name]] == [fuzz]  # One.
    results.unlink()
    adapter.run_script([fuzz], repo, results, adapter.FIXTURE_FAMILY)
    assert results_of(results) == [expected[1]]

    rows[1]["until"] = "first target decision for seat 1"
    rows[2]["name"] = "renamed"
    definitions.write_text(json.dumps({"fixtures": rows}))
    names = {line["check"] for line in adapter.fixture_checks(repo)}
    assert names == {
        fixed,
        "script-fixtures:fixtures/fuzz/theirs",
        "script-fixtures:fixtures/renamed/yours",
    }

    (repo / alpha).write_text(card("Alpha") + "CARD.creating(TOKENS)")
    assert adapter.fixture_checks(repo)[0]["inputs"] == [adapter.CARDS]


def test_duplicate_fixture_names_keep_the_full_inputs(repo: Path) -> None:
    rows = adapter.fixture_definitions(repo)
    rows.append({**rows[0], "seed": 2})
    (repo / adapter.FIXTURES).write_text(json.dumps({"fixtures": rows}))
    checks = adapter.fixture_checks(repo)
    assert checks[0] == checks[2]
    assert checks[0]["inputs"] == [adapter.FIXTURES, adapter.CARDS]
    assert "digest" not in checks[0]


def test_overlapping_fixture_decks_scan_each_card_path_once(
    repo: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    decks = repo / adapter.DECKS
    decks.parent.mkdir(parents=True)
    decks.write_text("""
        "starter" => Some(NamedDeck { list: STARTER, shared: false, }),
        "other" => Some(NamedDeck { list: OTHER, shared: false, }),
        pub const STARTER: &[(u8, &str)] = &[(4, names::ALPHA),];
        pub const OTHER: &[(u8, &str)] = &[(2, names::ALPHA_FACE), (2, names::BETA),];
        """)
    (repo / adapter.SET_GROUPS).write_text(
        json.dumps({"groups": [{"crate": "cards_1", "sets": ["set"]}]})
    )
    card_store.write(
        repo / adapter.STORE,
        [
            card_store.line(
                "card",
                name,
                {
                    "name": name,
                    "first_set": "set",
                    "faces": [{"name": name}],
                    "scryfall_id": name,
                },
            )
            for name in ("Alpha", "Beta")
        ]
        + [
            card_store.line(
                "card", "Alpha Face", {"alias": "Alpha", "scryfall_id": "Alpha"}
            )
        ],
    )
    original = [
        {"name": "opening", "decks": ["starter", "other"]},
        {"name": "reversed", "decks": ["other", "starter"], "until": "seat 1"},
        {"name": "open", "decks": ["starter", "fuzz:1"]},
    ]
    alpha = f"{adapter.CARDS}/cards_1/set/alpha.rs"
    beta = f"{adapter.CARDS}/cards_1/set/beta.rs"
    reads: list[str] = []
    read_text: Callable[..., str] = Path.read_text

    def count_reads(path: Path, *args: Any, **kwargs: Any) -> str:
        if path.is_relative_to(repo / adapter.CARDS):
            reads.append(path.relative_to(repo).as_posix())
        return read_text(path, *args, **kwargs)

    monkeypatch.setattr(Path, "read_text", count_reads)
    definitions = repo / adapter.FIXTURES
    renamed = [original[0], {**original[1], "name": "renamed"}, original[2]]
    for rows in (original, renamed):
        reads.clear()
        definitions.write_text(json.dumps({"fixtures": rows}))
        assert adapter.fixture_checks(repo) == [
            {
                "check": f"script-fixtures:fixtures/{row['name']}/{seat}",
                "digest": hashlib.sha256(
                    json.dumps(row, sort_keys=True).encode()
                ).hexdigest(),
                "inputs": inputs,
            }
            for row, seat, inputs in zip(
                rows,
                ("yours", "theirs", "yours"),
                ([alpha, beta], [alpha, beta], [adapter.CARDS]),
            )
        ]
        assert sorted(reads) == [alpha, beta]


def test_duplicate_fixture_fields_are_rejected_before_reencoding(repo: Path) -> None:
    (repo / adapter.FIXTURES).write_text(
        '{"fixtures": [{"name": "opening", "seed": 1, "seed": 2}]}'
    )
    with pytest.raises(ValueError, match="duplicate field"):
        adapter.fixture_checks(repo)


def test_a_card_named_only_in_a_comment_is_not_a_reference() -> None:
    text = (
        '/// Copies "Mana Crypt" like Card::Ponder would.\n'
        "const A: &str = Card::Opt; // Card::Brainstorm\n"
        '/* Card::Divination */ const B: &str = "Lightning // Bolt";\n'
    )
    assert adapter.references(text) == {"opt", "lightningbolt"}


def test_every_input_a_check_prints_is_in_check_inputs(repo: Path) -> None:
    """Ignite judges the family without a listing by its `check_inputs`, and refuses a check
    that prints an input they do not name."""
    declared = tomllib.loads(MANIFEST.read_text())["family"]["script"]["check_inputs"]
    printed = {i for c in adapter.script_checks(repo, []) for i in c.get("inputs", [])}
    assert printed <= set(declared)
