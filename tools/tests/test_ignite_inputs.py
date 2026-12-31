"""Every Ignite check family declares the Python modules its adapter loads.

A check's input hash covers only what its family declares (docs/ignite.md, "Input hashes"),
so a family whose adapter imports a module it does not declare keeps its cached passes when
that module changes. A family run as `python -m vellum_tools.ignite.<adapter>` loads the
adapter, its parent packages and everything they import when the module is loaded. This test
follows those imports and fails on any module the family's `inputs` do not cover.

Imports inside functions are not followed, except from the modules a family hashes through
`digest_inputs` (see `deep_in`): the adapters defer orchestration imports that way on purpose,
and following them everywhere would make nearly every family read all of `tools/`.
"""

from __future__ import annotations

import ast
import functools
import json
import re
import subprocess
import tomllib
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest

from vellum_tools.test_modules import is_test_module
from vellum_tools.ignite import client_validation, python, rules, script
from vellum_tools.ignite.cygnus_parity import cygnus_inventory, evidence_gaps

REPO: Path = Path(__file__).resolve().parents[2]
ADAPTER: re.Pattern[str] = re.compile(r"-m (vellum_tools\.ignite\.\w+)")


def imported_at_load(
    module: str, files: dict[str, Path], deep: bool = False
) -> set[str]:
    """The project modules `module` imports outside functions and `TYPE_CHECKING` blocks,
    with their parent packages. With `deep`, imports inside functions and classes count too.
    """
    path = files[module]
    package = module if path.name == "__init__.py" else module.rpartition(".")[0]
    names: set[str] = set()
    pending: list[ast.stmt] = list(ast.parse(path.read_text()).body)
    while pending:
        node = pending.pop()
        if isinstance(node, ast.If):
            if "TYPE_CHECKING" not in ast.unparse(node.test):
                pending.extend(node.body + node.orelse)
        elif isinstance(node, (ast.Try, ast.TryStar)):
            pending.extend(node.body + node.orelse + node.finalbody)
            for handler in node.handlers:
                pending.extend(handler.body)
        elif deep and isinstance(
            node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef, ast.With)
        ):
            pending.extend(node.body)
        elif deep and isinstance(node, (ast.For, ast.While)):
            pending.extend(node.body + node.orelse)
        elif isinstance(node, ast.Import):
            names.update(alias.name for alias in node.names)
        elif isinstance(node, ast.ImportFrom):
            base = node.module or ""
            if node.level:
                parts = package.split(".")
                parts = parts[: len(parts) - (node.level - 1)]
                base = ".".join(parts + ([node.module] if node.module else []))
            names.add(base)
            names.update(f"{base}.{alias.name}" for alias in node.names)
    found: set[str] = set()
    for name in names:
        while name:
            if name in files:
                found.add(name)
            name = name.rpartition(".")[0]
    return found


def closure(
    adapter: str, files: dict[str, Path], deep: Callable[[str], bool] | None = None
) -> set[str]:
    """Every project module that loading `adapter` loads, `adapter` included. For a module
    that `deep` accepts, also every module one of its functions may import when it runs.
    """
    seen: set[str] = set()
    stack = [adapter]
    while stack:
        module = stack.pop()
        if module in seen or module not in files:
            continue
        seen.add(module)
        stack.extend(imported_at_load(module, files, bool(deep and deep(module))))
    return seen


def loaded(
    adapter: str, files: dict[str, Path], deep: Callable[[str], bool] | None = None
) -> list[str]:
    """The paths, relative to the repository, of the modules in `closure`."""
    return sorted(
        files[m].relative_to(REPO).as_posix() for m in closure(adapter, files, deep)
    )


def deep_in(files: dict[str, Path], digest_inputs: list[str]) -> Callable[[str], bool]:
    """Accepts the modules a family hashes through its listing digest (`digest_inputs`).
    A function in one of them may import a module only when it runs (the oracle's
    `xmage_java` imports `xmage_start` that way), and an edit to that module would relist
    nothing. Other modules defer imports on purpose, and following those would make nearly
    every family read all of `tools/`."""
    patterns = [pattern(p) for p in digest_inputs]
    return lambda module: any(
        p.match(files[module].relative_to(REPO).as_posix()) for p in patterns
    )


def pattern(text: str) -> re.Pattern[str]:
    """A manifest path pattern (docs/ignite.md, "Declaring a family") as a regular expression
    that also matches every path below a named directory."""
    out = ""
    i = 0
    while i < len(text):
        if text.startswith("**/", i):
            out, i = out + "(?:.*/)?", i + 3
        elif text.startswith("**", i):
            out, i = out + ".*", i + 2
        elif text[i] == "*":
            out, i = out + "[^/]*", i + 1
        elif text[i] == "?":
            out, i = out + "[^/]", i + 1
        else:
            out, i = out + re.escape(text[i]), i + 1
    return re.compile(out + "(?:/.*)?$")


def undeclared() -> dict[str, list[str]]:
    """For each family with a Python adapter, the modules it loads and does not declare."""
    files = python.project_files(REPO / "tools")
    missing: dict[str, list[str]] = {}
    for manifest in sorted((REPO / "ignite" / "checks").glob("*.toml")):
        families = tomllib.loads(manifest.read_text()).get("family", {})
        for name, family in families.items():
            found = ADAPTER.search(str(family.get("list") or family.get("run") or ""))
            if not found:
                continue
            # A module named in `digest_inputs` is declared too: the family's listing is kept
            # under a hash covering it, and its effect reaches a check through the digest.
            declared = [
                pattern(p)
                for p in [*family["inputs"], *family.get("digest_inputs", [])]
                if not p.startswith("crate")
            ]
            deep = deep_in(files, family.get("digest_inputs", []))
            gaps = [
                path
                for path in loaded(found.group(1), files, deep)
                if not any(d.match(path) for d in declared)
            ]
            if gaps:
                missing[f"{manifest.name}: family.{name}"] = gaps
    return missing


def test_the_exporters_tests_are_selected_by_what_they_read_alone() -> None:
    """Tickets that write cards land every few minutes, and each landing's next pass runs the
    tests whose inputs the landings before it changed. The exporters' tests once had most of
    `engine/`, `data/` and every test's fixtures among their inputs, so nearly every landing
    selected them, and a ticket that touched none of those spent 97 minutes running them.
    """
    project = REPO / "tools"
    files = python.project_files(project)
    graph = python.import_graph(files)
    record = python.load_record(REPO)
    family = tomllib.loads((REPO / "ignite/checks/python.toml").read_text())["family"]
    fixtures = "tools/tests/fixtures/"
    own = {
        "test_xmage": ["tools/src/vellum_tools/xmage_answer.py", "scenarios-xmage"],
        "test_forge": ["tools/src/vellum_tools/forge_payment.py", "scenarios-forge"],
    }
    for test, (module, fixture) in own.items():
        inputs = {
            *family["pytest"]["inputs"],
            *python.test_inputs(
                f"tests/{test}.py", project, files, graph, REPO, record
            ),
        }
        for path in (
            f"tools/tests/{test}.py",
            module,
            f"{fixtures}{fixture}.json",
            "data/card-store.tsv",
        ):
            assert python.covers(inputs, path), f"{test} reads {path}"
        for path in (
            "engine/cards/cards_1993/lea/counterspell.rs",
            "engine/crates/vellum_card_text/src/render/clauses.rs",
            "data/card-text-allowlist.json",
            "data/oracle-exporter-gaps.json",
            "data/pytest-reads.json",
            "data/ui-conventions.json",
            f"{fixtures}phase-draft.json",
            "tools/src/vellum_tools/client/pack.py",
        ):
            assert not python.covers(inputs, path), f"{test} does not read {path}"


def test_every_family_declares_the_modules_its_adapter_loads() -> None:
    """A module a family loads and does not declare can change without rerunning any of the
    family's checks. The oracle families name their exporters by prefix (`forge*.py` and
    `xmage*.py`), so a new one is declared without a manifest edit.
    """
    assert undeclared() == {}


def test_module_selection_names_the_python_that_checks_a_module() -> None:
    """An edit to a tool outside `TOOLS` selects no module crate."""
    from vellum_tools.ignite import modules

    files = python.project_files(REPO / "tools")
    package = "tools/src/vellum_tools/modules/"
    # Scaffolding and the separate inactive-module source check do not lint or test roles.
    unread = {f"{package}sync.py", f"{package}idle.py"}
    names = {p.relative_to(REPO).as_posix(): m for m, p in files.items()}
    checking = {p for p in names if p in modules.TOOLS or p.startswith(package)}
    assert set(modules.TOOLS) <= checking
    imported = {
        files[m].relative_to(REPO).as_posix()
        for path in checking - unread
        for m in imported_at_load(names[path], files)
        if m in files
    }
    assert imported <= checking


def test_card_text_declares_the_modules_that_compare_text() -> None:
    """The family runs through `ignite.rust`, which imports the card-text adapter inside a
    function, so the test above never reaches the modules that compare the texts. An
    undeclared one can change what passes while every card keeps its cached pass.
    """
    files = python.project_files(REPO / "tools")
    manifest = tomllib.loads((REPO / "ignite" / "checks" / "rust.toml").read_text())
    declared = [pattern(p) for p in manifest["family"]["card-text"]["inputs"]]
    gaps = [
        path
        for path in loaded("vellum_tools.ignite.card_text", files)
        if not any(d.match(path) for d in declared)
    ]
    assert gaps == []


def test_the_oracle_family_hashes_only_its_run_modules_whole() -> None:
    """Each edit to a module in the oracle family's `inputs` reruns all ~14,400 of its checks,
    while a module that only builds the exported Java and Forge JSON is hashed through each
    check's digest and reruns only the scenarios whose export it changed. In the 7 days to
    2026-12-10, 22 tip rounds reran the whole family for an edit to such a module alone. A
    module left out of `inputs` while its code decides a verdict keeps stale verdicts. So the
    fixed oracle families' Python `inputs` are exactly the adapter's `RUN_MODULES`. The
    generated family discovers new scenarios when it runs, so it uses a different input list.
    """
    from vellum_tools.ignite import oracle

    families = tomllib.loads((REPO / "ignite/checks/oracle.toml").read_text())["family"]
    for name in ("oracle", "oracle-nightly"):
        modules = {p for p in families[name]["inputs"] if p.endswith(".py")}
        assert modules == set(oracle.RUN_MODULES), name

    findings = "tools/src/vellum_tools/ignite/oracle_findings.py"
    assert findings in families["oracle-generated"]["inputs"]
    assert all(
        findings not in families[name]["inputs"]
        for name in ("oracle", "oracle-nightly")
    )


def test_card_scenario_listing_and_runs_need_the_compiled_registry() -> None:
    rust = tomllib.loads((REPO / "ignite/checks/rust.toml").read_text())
    family = rust["family"]["card-scenarios"]
    assert family["needs"] == ["python-env", "engine-scenario"]
    assert family.get("list_needs", family["needs"]) == family["needs"]
    inputs = rust["product"]["engine-scenario"]["inputs"] + family["digest_inputs"]
    assert read_by("engine/cards/cards_1993/lea/lightning_bolt.rs", inputs)
    assert read_by("engine/crates/vellum_cards/src/lib.rs", inputs)
    assert read_by("engine/crates/vellum_cards/src/derive/plan.rs", inputs)
    assert read_by("engine/crates/vellum_card_shared/src/props.rs", inputs)
    assert not read_by("engine/crates/vellum_cards/tests/main.rs", inputs)


def test_oracle_listing_inputs_follow_the_scenario_build() -> None:
    rust = tomllib.loads((REPO / "ignite/checks/rust.toml").read_text())
    scenario = rust["product"]["engine-scenario"]["inputs"]
    families = tomllib.loads((REPO / "ignite/checks/oracle.toml").read_text())["family"]
    for name in ("oracle", "oracle-nightly"):
        digests = families[name]["digest_inputs"]
        assert set(scenario).issubset(digests), name
        assert read_by("engine/cards/cards_1993/lea/lightning_bolt.rs", digests), name
        assert read_by("engine/crates/vellum_cards/src/derive/plan.rs", digests), name
        assert read_by("docs/sample-decks/example.txt", digests), name
        assert read_by("data/card-store.tsv", digests), name
        assert read_by("tools/oracles/VellumForgeHarness.java", digests), name
        assert not read_by("engine/crates/vellum_cards/tests/main.rs", digests), name
        assert not read_by("engine/crates/vellum_bench/count-gate.toml", digests), name
        assert not read_by("engine/crates/vellum_cli_main/src/main.rs", digests), name


def test_every_oracle_harness_file_belongs_to_one_engine() -> None:
    """Each engine's checks hash only that engine's harness files, so a harness file that
    `SIDE_GLOBS` matches but no engine names would change no digest when edited."""
    from vellum_tools.ignite import oracle

    found = {
        p.relative_to(REPO).as_posix()
        for g in oracle.SIDE_GLOBS
        for p in REPO.glob(g)
        if p.is_file()
    }
    named = [f for files in oracle.ENGINE_SIDES.values() for f in files]
    assert sorted(named) == sorted(found)


def test_every_in_scope_family_can_run_on_cygnus() -> None:
    inventory, gaps = cygnus_inventory(REPO)
    # An empty inventory has no gaps either, so require that families were found.
    assert inventory, "the cygnus inventory lists no families"
    assert gaps == [], f"families with no cygnus enrollment: {gaps}"


def test_legacy_scenario_edits_require_recording_references_on_linux() -> None:
    name = "recording-references"
    manifest = REPO / "ignite/checks/recording-references.toml"
    family = tomllib.loads(manifest.read_text())["family"][name]
    config = tomllib.loads((REPO / "ignite.toml").read_text())
    assert family["platforms"] == "any"
    assert family["stage"] == "candidate" and family["legacy_stage"] == "gate"
    assert not family.get("always", False)
    assert not family.get("zero_extra_builds_always_when")
    # A landing that edits a card, or a library scenario that plays it, runs that card's check
    # in its own gate, so it cannot remove a recording the corpus names.
    assert family["own_inputs_run_in_gate"]
    gated = [pattern(path) for path in family["gate_list_paths"]]
    for changed in (
        "engine/cards/cards_2018/dom/damping_sphere.rs",
        "engine/crates/vellum_cards/src/library/costs.rs",
    ):
        assert any(p.fullmatch(changed) for p in gated)
    assert name not in config["rules"]["protected"]
    assert name in config["rules"]["rollback_protected"]
    assert name in config["machine"]["cygnus"]["families"]
    assert name not in config["pool"]["cloud"]["skips"]
    assert set(family["needs"]) == {"engine-cli", "python-env"}
    assert family["list_needs"] == ["python-env"]
    paths = [pattern(path) for path in family["legacy_always_when"]]
    for changed in (
        "engine/cards/cards_2018/dom/damping_sphere.rs",
        "engine/crates/vellum_cards/src/library/costs.rs",
        "data/client/corpus.txt",
    ):
        assert any(p.fullmatch(changed) for p in paths)
    assert not any(p.fullmatch("tools/worker/intake/src/index.ts") for p in paths)


def test_fixture_definitions_key_discovery_and_individual_replays() -> None:
    checks = REPO / "ignite/checks"
    family = tomllib.loads((checks / "script.toml").read_text())["family"]
    fixture = family["script-fixtures"]
    product = tomllib.loads((checks / "rust.toml").read_text())["product"]["engine-cli"]
    path = "data/client/fixtures.json"
    assert fixture["list_needs"] == ["python-env"] and "engine-cli" in fixture["needs"]
    assert path in fixture["digest_inputs"]
    assert not any(
        pattern(rule).fullmatch(path) for rule in fixture["inputs"] + product["inputs"]
    )


def test_fixture_listing_keeps_its_selection_after_replay_only_edits() -> None:
    family = tomllib.loads((REPO / "ignite/checks/script.toml").read_text())["family"]
    fixture = family["script-fixtures"]
    listing = fixture["list_inputs"] + fixture["digest_inputs"]
    for path in (
        "data/client/fixtures.json",
        "engine/cards/cards_2018/dom/damping_sphere.rs",
        "engine/crates/vellum_card_names/src/lib.rs",
        "data/card-store.tsv",
        "data/set-groups.json",
        "tools/src/vellum_tools/ignite/script.py",
        "tools/src/vellum_tools/card_files.py",
    ):
        assert any(pattern(rule).fullmatch(path) for rule in listing), path
    for path in (
        "engine/crates/vellum_rules/src/lib.rs",
        "docs/sample-decks/legacy-jeskai-control.txt",
    ):
        assert not any(pattern(rule).fullmatch(path) for rule in listing), path


def test_scenario_names_are_checked_on_linux_without_a_native_client() -> None:
    config = tomllib.loads((REPO / "ignite.toml").read_text())
    families = tomllib.loads((REPO / "ignite/checks/client.toml").read_text())["family"]
    source = families["client-source"]
    assert "client-source" in config["machine"]["cygnus"]["families"]
    assert "client-source" not in config["pool"]["cloud"]["skips"]
    assert source["always"] and source["platforms"] == "any"
    # The static rules need only Python: listing or running them builds nothing.
    assert source["needs"] == ["python-env"]
    assert "compiles_in_adapter" not in source
    assert source["list"].endswith("client-source list")
    native = families["client-validation"]
    for path in (
        "engine/cards/cards_2018/dom/damping_sphere.rs",
        "engine/crates/vellum_cards/src/library/costs.rs",
        "engine/crates/vellum_cli/src/specs/mod.rs",
        "engine/crates/vellum_rules/src/lib.rs",
    ):
        assert not any(
            pattern(glob).fullmatch(path)
            for glob in native["zero_extra_builds_always_when"]
        )


def test_cygnus_evidence_requires_every_listed_check_and_local_measurement() -> None:
    def passed(check: str, machine: str = "cygnus-id") -> dict[str, object]:
        return {
            "check": check,
            "outcome": "pass",
            "cached": False,
            "machine": machine,
            "os": "linux",
            "revision": "verified-tip",
        }

    listings = {"counts": ["counts:rollouts"], "rust": ["rust:a", "rust:b"]}
    expected = {*listings, "exhaust"}
    evidence = {
        "listings": listings,
        "results": [passed("counts:rollouts", "other-linux-id"), passed("rust:a")],
    }
    assert evidence_gaps(expected, evidence, "verified-tip", "cygnus-id", "linux") == [
        "exhaust: no listing or idle sample",
        "counts:rollouts: verdict is from a different verifier or revision",
        "rust:b: missing verdict",
    ]
    evidence = {
        "listings": {**listings, "exhaust": ["exhaust:sample"]},
        "results": [
            passed(check)
            for check in ["counts:rollouts", "rust:a", "rust:b", "exhaust:sample"]
        ],
    }
    assert evidence_gaps(expected, evidence, "verified-tip", "cygnus-id", "linux") == []


def test_the_closure_follows_imports_at_load_and_skips_those_in_functions(
    tmp_path: Path,
) -> None:
    package = tmp_path / "src" / "pkg"
    package.mkdir(parents=True)
    (package / "__init__.py").write_text("")
    (package / "a.py").write_text(
        "try:\n    from . import b\nexcept ImportError:\n    from . import fallback\n"
        "\ndef f():\n    from . import c\n"
    )
    (package / "b.py").write_text("import pkg.d\n")
    (package / "c.py").write_text("")
    (package / "d.py").write_text("")
    (package / "fallback.py").write_text("")
    files = python.project_files(tmp_path)
    at_load = {"pkg", "pkg.a", "pkg.b", "pkg.d", "pkg.fallback"}
    assert closure("pkg.a", files) == at_load
    assert closure("pkg.a", files, lambda m: m == "pkg.a") == at_load | {"pkg.c"}


@functools.cache
def client_packages() -> dict[str, Any]:
    """The client workspace's own packages and those it takes from this repository. A test
    that replaces `subprocess.run` calls this first."""
    meta = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked"],
        cwd=REPO / "client",
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    return {p["name"]: p for p in json.loads(meta)["packages"] if not p["source"]}


def read_by(path: str, inputs: list[str], *, skips_test_modules: bool = False) -> bool:
    """Whether a check with `inputs` hashes `path`, resolving each `crate-lib:` pattern to
    the package and its runtime dependencies, without their tests, benches and examples.
    Products that set `skips_test_modules` also leave unit test modules out of that expansion.
    """
    globs = [p for p in inputs if not p.startswith("crate-lib:")]
    if any(pattern(glob).fullmatch(path) for glob in globs):
        return True
    packages = client_packages()
    stack = [p.removeprefix("crate-lib:") for p in inputs if p not in globs]
    seen: set[str] = set()
    while stack:
        name = stack.pop()
        if name in seen:
            continue
        seen.add(name)
        directory = Path(packages[name]["manifest_path"]).parent.relative_to(REPO)
        if Path(path).is_relative_to(directory):
            below = Path(path).relative_to(directory).parts
            unit_test = (
                skips_test_modules
                and below[:1] == ("src",)
                and is_test_module("/".join(below[1:]))
            )
            if below[0] not in ("tests", "benches", "examples") and not unit_test:
                return True
        stack.extend(
            d["name"]
            for d in packages[name]["dependencies"]
            if d["name"] in packages and d["kind"] != "dev"
        )
    return False


def test_narrow_changes_leave_client_validation_out_of_the_gate() -> None:
    """A landing that edits only files neither check reads keeps the corpus and tuning
    results, so a recent catch does not run them again. Candidate and tip verification list
    every check whatever changed."""
    checks = tomllib.loads((REPO / "ignite/checks/client.toml").read_text())
    family = checks["family"]["client-validation"]
    triggers = family["zero_extra_builds_always_when"]
    tuning, corpus, _mechanics = client_validation.checks()
    for path in (
        "engine/crates/vellum_bench/count-gate.toml",
        "engine/crates/vellum_exhaust/src/main.rs",
        "engine/crates/vellum_rules_tests/src/lib.rs",
        "engine/crates/vellum_rules/tests/example.rs",
        "tools/src/vellum_tools/client/app.py",
        "ignite/checks/client.toml",
    ):
        assert not read_by(path, corpus.inputs), path
        assert not read_by(path, tuning.inputs), path
        assert not any(pattern(glob).fullmatch(path) for glob in triggers), path
    for path in (
        "engine/crates/vellum_rules/src/lib.rs",
        "engine/cards/cards_2018/dom/damping_sphere.rs",
        "client/crates/vellum_inspect/src/pages.rs",
        "client/crates/vellum_record/src/main.rs",
        "data/client/corpus.txt",
        "data/client/fixtures.json",
    ):
        assert read_by(path, corpus.inputs), path
    assert read_by("data/client/card.json", tuning.inputs)
    assert "gate_list_paths" in family
    assert "data/card-store.tsv" in family["gate_list_paths"]
    assert "engine/cards/**" in family["gate_list_paths"]


def test_every_crate_input_names_a_workspace_package() -> None:
    """A `crate:` input that names no package leaves every check of its family unresolvable,
    so each would be `incomplete` forever. Cargo package names may use `-` where the
    directory uses `_`."""
    packages: set[str] = set()
    for manifest_path in (
        REPO / "Cargo.toml",
        REPO / "ignite" / "Cargo.toml",
    ):
        out = subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--no-deps"]
            + ["--manifest-path", str(manifest_path)],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        packages.update(p["name"] for p in json.loads(out)["packages"])
    named: set[str] = set()
    for manifest in (REPO / "ignite" / "checks").glob("*.toml"):
        parsed = tomllib.loads(manifest.read_text())
        for table in ("family", "product"):
            for entry in parsed.get(table, {}).values():
                for p in entry.get("inputs", []) + entry.get("digest_inputs", []):
                    if p.startswith("crate:"):
                        named.add(p.removeprefix("crate:"))
                    elif p.startswith("crate-lib:"):
                        named.add(p.removeprefix("crate-lib:"))
    assert named - packages == set()


def test_engine_test_only_modules_are_named_so_that_products_skip_them() -> None:
    """A product with `skips_test_modules` knows a test module by its name alone. A module
    that only tests compile but that is named otherwise stays an input, so an edit to it
    builds the program again and repeats every check that runs it."""
    declaration = re.compile(
        r'#\[cfg\(test\)\]\n(?:#\[path = "([^"]+)"\]\n)?'
        r"(?:pub(?:\(crate\))? )?mod \w+;"
    )
    for source, modules in {
        "vellum_cards/src/mutation.rs": 2,
        "vellum_kernel/src/rule_changes.rs": 1,
    }.items():
        file = REPO / "engine" / "crates" / source
        paths = [m[1] for m in declaration.finditer(file.read_text()) if m[1]]
        assert len(paths) >= modules, source
        for path in paths:
            assert (file.parent / path).is_file(), path
            assert "tests" in Path(path).parts[:-1], path


def test_engine_products_uses_crate_lib_and_omits_non_compile_inputs() -> None:
    """`engine-scenario` and `engine-cli` compile only libraries and binaries, never test targets
    or runtime-only decks. `engine-scenario` and `card-text` also omit CLI-only crates and
    embedded data files that `vellum_scenario` does not compile."""
    manifest = tomllib.loads((REPO / "ignite" / "checks" / "rust.toml").read_text())
    scenario_inputs = manifest["product"]["engine-scenario"]["inputs"]
    cli_inputs = manifest["product"]["engine-cli"]["inputs"]
    card_text_inputs = manifest["family"]["card-text"]["inputs"]
    for inputs in (scenario_inputs, cli_inputs, card_text_inputs):
        assert not [p for p in inputs if p.startswith("crate:")]
        assert "docs/sample-decks/**" not in inputs
    assert "engine/crates/vellum_cli_main/Cargo.toml" in scenario_inputs
    assert "crate-lib:vellum_cards" in scenario_inputs
    assert "crate-lib:vellum_card_build" in scenario_inputs
    assert "crate-lib:vellum_workspace_hack" in scenario_inputs
    assert "crate-lib:vellum_cli_main" in cli_inputs
    assert "crate-lib:vellum_cards" in cli_inputs
    assert "crate-lib:vellum_workspace_hack" in cli_inputs
    assert "data/deck-printings.csv" in cli_inputs
    cli_only = {
        "crate-lib:vellum_cli_main",
        "crate-lib:vellum_cli",
        "crate-lib:vellum_protocol",
        "crate-lib:vellum_save",
        "crate-lib:vellum_session",
        "crate-lib:vellum_words",
        "crate-lib:vellum_messages",
        "crate-lib:vellum_search",
        "crate-lib:vellum_console",
        "crate-lib:vellum_view",
        "crate-lib:vellum_threads",
        "crate-lib:vellum_card_records",
        "data/words/**",
        "data/ui-conventions.json",
        "data/save-breaks.json",
        "data/deck-printings.csv",
    }
    assert set(scenario_inputs).isdisjoint(cli_only)
    assert "crate-lib:vellum_scenario" in card_text_inputs
    for omitted in (
        "data/save-breaks.json",
        "data/ui-conventions.json",
        "data/words/**",
        "docs/sample-decks/**",
    ):
        assert omitted not in card_text_inputs


def test_engine_clippy_tracks_embedded_data_and_skips_runtime_decks() -> None:
    """Clippy builds test targets that embed data. Both the product and family can
    reuse their results when only runtime data changes. Data that only some packages
    compile in is an input of their checks instead (`rust.EMBEDDED`)."""
    manifest = tomllib.loads((REPO / "ignite" / "checks" / "rust.toml").read_text())
    product = manifest["product"]["clippy"]
    family = manifest["family"]["clippy"]
    assert "clippy" in family["needs"]
    compile_inputs = [pattern(p) for p in product["inputs"]]
    embedded = [
        "data/card-store.tsv",
        "data/catalogs.json",
        "data/deck-printings.csv",
        "data/set-groups.json",
    ]
    assert [
        path for path in embedded if not any(p.match(path) for p in compile_inputs)
    ] == []
    all_inputs = [*compile_inputs, *(pattern(p) for p in family["inputs"])]
    runtime = ["docs/sample-decks/legacy-jeskai-control.txt"]
    assert [path for path in runtime if any(p.match(path) for p in all_inputs)] == []


def test_iroh_family_scopes_inputs_to_vellum_link_iroh() -> None:
    """`[family.iroh]` lists and runs only `vellum_link_iroh`, so its inputs must name
    `crate:vellum_link_iroh` rather than `crate-closure` (which expands across every crate in
    reached workspaces and triggers `[product.iroh-tests]` builds on unrelated edits).
    """
    manifest = tomllib.loads((REPO / "ignite" / "checks" / "rest.toml").read_text())
    family_inputs = manifest["family"]["iroh"]["inputs"]
    product_inputs = manifest["product"]["iroh-tests"]["inputs"]
    assert "crate-closure" not in family_inputs
    assert "crate:vellum_link_iroh" in family_inputs
    assert "crate:vellum_link_iroh" in product_inputs
    assert "crate:vellum_test_relay" in family_inputs
    assert "crate:vellum_test_relay" in product_inputs


def test_native_checks_track_production_crates_and_host_build_inputs() -> None:
    families = tomllib.loads((REPO / "ignite" / "checks" / "script.toml").read_text())[
        "family"
    ]
    desktop_hosts = {"native-app", "native-swap"}
    for name in ("native-app", "native-swap", "native-ios", "native-android"):
        inputs = families[name]["inputs"]
        assert "crate-lib:vellum_app" in inputs
        assert not {"client/**", "engine/crates/**", "engine/cards/**"}.intersection(
            inputs
        )
        assert "client/crates/**/stories/**" in inputs
        assert "data/deck-printings.csv" in inputs
        assert ("client/crates/vellum_client/tests/c/**" in inputs) == (
            name in desktop_hosts
        )
        assert ("crate-lib:vellum_desktop" in inputs) == (name in desktop_hosts)
        assert ("client/crates/vellum_desktop/tests/stubs/**" in inputs) == (
            name in desktop_hosts
        )
    assert (
        "tools/src/vellum_tools/client/recovery_smoke.py"
        in families["native-app"]["inputs"]
    )
    assert any(
        pattern(value).match("data/audio/assets/music/game-0.m4a")
        for value in families["native-ios"]["inputs"]
    )


def test_wine_dispatch_during_gate_rollback() -> None:
    """The hub ignores paths for nightly checks until rollback restores the gate.
    Explicit checks and regressions use the family's platforms in either case.
    """
    families: dict[str, dict[str, Any]] = {
        name: family
        for manifest in ("client", "script")
        for name, family in tomllib.loads(
            (REPO / f"ignite/checks/{manifest}.toml").read_text()
        )["family"].items()
        if name.startswith("client-windows-") and family["platforms"] == ["linux"]
    }
    cygnus = tomllib.loads((REPO / "ignite.toml").read_text())["machine"]["cygnus"]
    for name in ("client-windows-test", "client-windows-swap"):
        family = families[name]
        assert family["kind"] == "regression"
        assert family["stage"] == "nightly"
        assert family["legacy_stage"] == "gate"
        assert not family.get("zero_extra_builds_only", False)
        assert not family.get("family_shares_only", False)
        assert family["defer_platforms"] == ["linux"]
        assert name in cygnus["families"] and name in cygnus["tip_families"]

    def required(path: str) -> set[str]:
        return {
            name
            for name, family in families.items()
            if any(pattern(glob).fullmatch(path) for glob in family["dispatch_paths"])
        }

    desktop = "client/crates/vellum_desktop"
    assert not required("ignite/checks/client.toml")
    for test in ("crash_monitor.rs", "macos_uninstall.rs", "support.rs"):
        path = f"{desktop}/tests/{test}"
        assert not required(path), path
        assert any(
            pattern(glob).fullmatch(path)
            for glob in families["client-windows-swap"]["inputs"]
        )
    for host in (
        "Cargo.toml",
        "app.rc",
        "build.rs",
        "src/swap.rs",
        "tests/stubs/ok.c",
    ):
        assert "client-windows-swap" in required(f"{desktop}/{host}"), host
    # A published installer cannot be fixed, so a change to it always runs under Wine.
    installer = required("client/crates/vellum_setup/src/install.rs")
    assert "client-windows-package" in installer
    assert "client-windows-swap" in required(
        "tools/src/vellum_tools/client/swap_windows.py"
    )
    assert "client-windows-test" in required(
        "tools/src/vellum_tools/ignite/client_windows.py"
    )
    assert {"client-windows-test", "client-windows-swap"} <= required(
        "tools/src/vellum_tools/windows_cross.py"
    )


def test_the_lightweight_client_check_is_a_cargo_product_for_only_the_public_interfaces() -> (
    None
):
    checks = tomllib.loads((REPO / "ignite/checks/client.toml").read_text())
    boundary = checks["family"]["client-boundary"]
    build = checks["product"]["client-boundary"]
    assert boundary["zero_extra_builds_only"] and boundary["builds"]
    assert boundary["needs"] == ["python-env", "client-boundary"]
    assert boundary["list_needs"] == ["python-env"]
    assert build["dir"] == "client" and build["compiles"]
    command = build["build"].split()
    assert command[:5] == ["cargo", "check", "--locked", "-p", "vellum_client"]
    assert "--no-default-features" in command
    assert "--target-dir target/boundary" in build["build"]
    assert "build.build-dir='target/boundary'" in command
    # A directory of its own: no test build waits for this check to release one.
    own = Path("client/target/boundary")
    assert build["outputs"] == [own.as_posix()]
    rust = tomllib.loads((REPO / "ignite/checks/rust.toml").read_text())
    for product in (rust["product"]["rust-tests"], checks["product"]["client-tests"]):
        for output in map(Path, product["outputs"]):
            assert not own.is_relative_to(output) and not output.is_relative_to(own)
    assert "crate-lib:vellum_client" in build["inputs"]
    protocol = {"vellum_protocol", "vellum_messages", "vellum_messages_build"}
    # The narrowed trigger lists only files the boundary build compiles; the test below holds
    # its exact contents.
    assert all(
        glob.startswith(tuple(f"engine/crates/{name}/" for name in protocol))
        for glob in boundary["zero_extra_builds_always_when"]
    )
    native = checks["family"]["client-validation"]
    assert native["always"] and native["list_needs"] == ["python-env"]
    for crate in protocol | {"vellum_rules"}:
        path = f"engine/crates/{crate}/src/lib.rs"
        assert not any(
            pattern(glob).fullmatch(path)
            for glob in native["zero_extra_builds_always_when"]
        )
    assert any(
        pattern(glob).fullmatch("data/client/corpus.txt")
        for glob in native["zero_extra_builds_always_when"]
    )


def test_the_boundary_build_leaves_out_the_cards_but_no_code_that_reads_a_view() -> (
    None
):
    """`lint_only` leaves out the build script's dependencies of `app_client`, which are what
    compiled the authored stories. Their code edits a `PlayerView`, so a renamed field would pass
    the gate if the command did not turn those features on itself."""
    checks = tomllib.loads((REPO / "ignite/checks/client.toml").read_text())
    command = checks["product"]["client-boundary"]["build"].split()
    assert checks["family"]["client-boundary"]["build_cfg"] == "lint_only"
    # A target's own `rustflags` replace `build.rustflags`.
    cargo = tomllib.loads((REPO / ".cargo/config.toml").read_text())
    own = [f"target.{t}" for t, table in cargo["target"].items() if "musl" not in t]
    for table in ("build", *own):
        assert f"{table}.rustflags=['--cfg=lint_only']" in command, table
    manifest = tomllib.loads((REPO / "client/crates/app_client/Cargo.toml").read_text())
    left_out = manifest["target"]["cfg(not(lint_only))"]["build-dependencies"]
    wanted = {
        f"{name}/{feature}"
        for name, dependency in left_out.items()
        for feature in dependency.get("features", [])
    }
    assert "game_probe/stories" in wanted
    assert wanted <= set(command[command.index("--features") + 1].split(","))


def test_boundary_check_skips_only_files_the_boundary_build_never_compiles() -> None:
    """Edits to protocol timing tests once forced the 700 CPU-second boundary build into the
    gate. The trigger now excludes exactly the test-only files, and nothing else."""
    checks = tomllib.loads((REPO / "ignite/checks/client.toml").read_text())
    globs: list[str] = checks["family"]["client-boundary"][
        "zero_extra_builds_always_when"
    ]

    def triggers(path: str) -> bool:
        return any(pattern(glob).fullmatch(path) for glob in globs)

    protocol = REPO / "engine/crates/vellum_protocol"
    messages = REPO / "engine/crates/vellum_messages"
    message_builder = REPO / "engine/crates/vellum_messages_build"
    test_only = {
        "engine/crates/vellum_protocol/src/script/timing/rules.rs",
        "engine/crates/vellum_protocol/src/script/timing/tests.rs",
        "engine/crates/vellum_protocol/src/script/timing/tests/examples.rs",
    }
    # Each of those files is reached only through a `#[cfg(test)]` module declaration.
    timing = (protocol / "src/script/timing.rs").read_text()
    for module in ("rules", "tests"):
        assert f"#[cfg(test)]\nmod {module};" in timing
    for crate in (protocol, messages, message_builder):
        for file in sorted(crate.rglob("*")):
            if not file.is_file():
                continue
            path = file.relative_to(REPO).as_posix()
            integration = "/tests/" in path and not path.startswith(
                "engine/crates/vellum_protocol/src/"
            )
            if path in test_only or integration:
                assert not triggers(path), path
            else:
                assert triggers(path), path
    # Real API changes, and files nobody has added yet, still require the boundary check.
    for path in (
        "engine/crates/vellum_protocol/src/protocol/view.rs",
        "engine/crates/vellum_protocol/src/protocol/new_module.rs",
        "engine/crates/vellum_protocol/src/lib.rs",
        "engine/crates/vellum_protocol/src/script/timing.rs",
        "engine/crates/vellum_protocol/src/script/timing/acts.rs",
        "engine/crates/vellum_messages/src/lib.rs",
        "engine/crates/vellum_messages_build/src/generate.rs",
        "engine/crates/vellum_protocol/Cargo.toml",
    ):
        assert triggers(path), path


@pytest.mark.parametrize(
    ("path", "prepares_boundary"),
    [
        ("data/client/corpus.txt", False),
        ("data/client/fixtures.json", False),
        ("data/client/conventions/exception.json", False),
        ("docs/sample-decks/dimir-hogaak.txt", False),
        ("engine/crates/vellum_protocol/tests/all/main.rs", False),
        ("client/crates/vellum_client/src/lib.rs", True),
        ("engine/crates/vellum_protocol/src/lib.rs", True),
        ("engine/crates/vellum_messages_build/src/generate.rs", True),
        ("client/crates/vellum_client/tests/c/header.c", True),
        ("data/client/card.json", True),
        ("data/deck-printings.csv", True),
        ("data/fonts.json", True),
    ],
)
def test_boundary_inputs_distinguish_replay_edits_from_compile_inputs(
    path: str, prepares_boundary: bool
) -> None:
    checks = tomllib.loads((REPO / "ignite/checks/client.toml").read_text())
    product = checks["product"]["client-boundary"]["inputs"]
    families = checks["family"]["client-boundary"]["inputs"]
    assert read_by(path, product) == prepares_boundary
    assert read_by(path, [*product, *families]) == prepares_boundary
    assert "Cargo.lock" not in product


def test_warm_python_does_not_make_a_compiling_adapter_free() -> None:
    families = {
        name: declaration
        for path in (REPO / "ignite/checks").glob("*.toml")
        for name, declaration in tomllib.loads(path.read_text())
        .get("family", {})
        .items()
    }
    for name, family in families.items():
        native = "vellum_tools.ignite.native_app" in family.get("run", "")
        if native or name in {
            "doctests",
            "allocations",
            "client-windows-test",
            "client-frame-counts",
            "client-startup-counts",
            "client-frame-trend",
            "counts",
            "ignite-clippy",
        }:
            assert family.get("compiles_in_adapter"), name

    # The phone Clippy adapter relies on a product to compile its units. Without
    # that dependency, a current Python environment could let it compile from cold.
    client = tomllib.loads((REPO / "ignite/checks/client.toml").read_text())
    phone_clippy = "client-phone-clippy"
    assert phone_clippy in families[phone_clippy]["needs"]
    assert client["product"][phone_clippy]["compiles"]

    lint = families["ignite-clippy"]
    assert lint["always"]
    triggers = lint["zero_extra_builds_always_when"]
    for path in (
        "ignite/crates/ignite_core/src/lib.rs",
        "tools/src/vellum_tools/ignite/rest.py",
    ):
        assert any(pattern(glob).fullmatch(path) for glob in triggers)
    assert not any(
        pattern(glob).fullmatch("engine/crates/vellum_rules/src/lib.rs")
        for glob in triggers
    )


def test_native_verification_uses_separate_candidate_and_scheduled_tiers() -> None:
    families = {
        name: declaration
        for manifest in ("client", "script")
        for name, declaration in tomllib.loads(
            (REPO / f"ignite/checks/{manifest}.toml").read_text()
        )["family"].items()
    }
    for name in ("client-clippy", "native-app"):
        assert families[name]["native_tier"] == "candidate", name
    scheduled = {name for name in families if name.startswith("client-windows-")}
    scheduled.update(("native-ios", "native-android", "native-package"))
    # The tier selects when the check is eligible. Each manifest sets its cadence.
    for name in sorted(scheduled):
        assert families[name]["native_tier"] == "scheduled", name


def test_check_families_use_list_inputs_for_fixed_listings() -> None:
    families = {
        name: declaration
        for manifest in ("client", "script", "oracle", "rust", "python")
        for name, declaration in tomllib.loads(
            (REPO / f"ignite/checks/{manifest}.toml").read_text()
        )["family"].items()
    }
    for name in ("oracle", "script", "rust", "client-test", "pytest"):
        assert "list_inputs" not in families[name]
    for name in (
        "native-app",
        "client-validation",
        "rust-format",
        "black",
        "pyre",
        "oracle-generated",
    ):
        assert families[name]["list_inputs"]


def test_boundary_enrollment_becomes_required_at_activation(tmp_path: Path) -> None:
    checks = tmp_path / "ignite/checks"
    checks.mkdir(parents=True)
    for path in (REPO / "ignite/checks").glob("*.toml"):
        (checks / path.name).write_bytes(path.read_bytes())
    text = (REPO / "ignite.toml").read_text()
    text = re.sub(r"(?m)^zero_extra_builds\s*=.*$", "", text)
    text = re.sub(r'"client-boundary"\s*,\s*', "", text)
    text = text.replace("[gate]", "[gate]\nzero_extra_builds = true", 1)
    config = tmp_path / "ignite.toml"
    config.write_text(text)
    _, gaps = cygnus_inventory(tmp_path)
    assert gaps == ["client-boundary: missing linux enrollment"]
    enrolled = text.replace(
        '"client-clippy", "client-validation"',
        '"client-boundary", "client-clippy", "client-validation"',
    )
    # A replace that matches nothing would leave the text unchanged and make
    # the check below pass for the wrong reason.
    assert enrolled != text, "the cygnus enrollment list no longer has this shape"
    config.write_text(enrolled)
    gaps = cygnus_inventory(tmp_path)[1]
    assert not gaps, f"enrolling client-boundary left gaps: {gaps}"


MODULE_BODY = "modules/dandan/rules/src/lib.rs"
OTHER_SOURCE = "client/crates/example/src/lib.rs"
TEST_SCENARIO = 'fn fixture() { vellum_cards::written_scenarios_for("Example"); }\n'


@pytest.fixture
def source_scope_repo(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    for rel, contents in (
        (MODULE_BODY, "fn action() -> bool { false }\n"),
        (OTHER_SOURCE, "<<<<<<< HEAD\n" + TEST_SCENARIO),
    ):
        file = tmp_path / rel
        file.parent.mkdir(parents=True)
        file.write_text(contents)
    rules.git(tmp_path, "init", "--quiet")
    rules.git(tmp_path, "config", "user.name", "Test")
    rules.git(tmp_path, "config", "user.email", "test@example.com")
    rules.git(tmp_path, "add", ".")
    rules.git(tmp_path, "commit", "--quiet", "-m", "chore: add source fixtures")
    monkeypatch.setenv("IGNITE_BASE", rules.git(tmp_path, "rev-parse", "HEAD").strip())
    return tmp_path


def test_source_gate_lists_and_checks_only_the_changed_module_files(
    source_scope_repo: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = source_scope_repo
    manifest = tomllib.loads((REPO / rules.SOURCE_MANIFEST).read_text())
    assert manifest["family"]["source"]["gate_list_paths"] == ["**"]
    monkeypatch.setenv("IGNITE_GATE_PATHS", json.dumps([MODULE_BODY]))
    (root / MODULE_BODY).write_text("fn action() -> bool { true }\n")

    listing = {
        entry["check"]: entry["inputs"] for entry in rules.listing("source", root)
    }
    assert "source:scenario-guards" not in listing
    # The module family applies the rules lint configuration to selected crates.
    assert "source:module-determinism" not in listing

    checks = rules.find("source", ["conflict-markers", "scenario-fixtures"])
    for check in checks:
        inputs = listing[check.full]
        assert MODULE_BODY in inputs
        assert all("*" not in p and p != OTHER_SOURCE for p in inputs)
        assert rules.result(check, root)["outcome"] == "pass"
    (root / MODULE_BODY).write_text("<<<<<<< HEAD\n" + TEST_SCENARIO)
    for check in checks:
        result = rules.result(check, root)
        assert result["outcome"] == "fail"
        assert str(result["at"]).startswith(f"{MODULE_BODY}:")


@pytest.mark.parametrize("rule_path", [rules.SELF, rules.SOURCE_MANIFEST])
def test_source_rule_edits_restore_all_inputs(
    source_scope_repo: Path, monkeypatch: pytest.MonkeyPatch, rule_path: str
) -> None:
    root = source_scope_repo
    rule_file = root / rule_path
    rule_file.parent.mkdir(parents=True)
    rule_file.write_text("# Changed source rules\n")
    monkeypatch.setenv("IGNITE_GATE_PATHS", json.dumps([rule_path]))
    listing = {
        entry["check"]: entry["inputs"] for entry in rules.listing("source", root)
    }
    assert set(listing) == {check.full for check in rules.family_checks("source")}
    assert "**/*.rs" in listing["source:scenario-fixtures"]
    (check,) = rules.find("source", ["scenario-fixtures"])
    assert rules.result(check, root)["at"] == f"{OTHER_SOURCE}:2"


def test_source_deletions_and_tip_keep_full_discovery(
    source_scope_repo: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = source_scope_repo
    monkeypatch.delenv("IGNITE_GATE_PATHS", raising=False)
    allowlist = root / "data/file-length-allowlist.json"
    allowlist.parent.mkdir()
    allowlist.write_text(json.dumps({OTHER_SOURCE: 900}))
    other = root / OTHER_SOURCE
    other.write_text(other.read_text() + "// fixture\n" * 898)
    rules.git(root, "add", ".")
    rules.git(root, "commit", "--quiet", "-m", "chore: allow a long source fixture")
    monkeypatch.setenv("IGNITE_BASE", rules.git(root, "rev-parse", "HEAD").strip())

    (length,) = rules.find("source", ["file-length"])
    assert rules.result(length, root)["outcome"] == "pass"
    other.unlink()

    expected = {check.full for check in rules.family_checks("source")}
    assert {entry["check"] for entry in rules.listing("source", root)} == expected
    assert "or gone" in str(rules.result(length, root)["message"])

    rules.git(root, "restore", OTHER_SOURCE)
    assert {entry["check"] for entry in rules.listing("source", root)} == expected
    (markers,) = rules.find("source", ["conflict-markers"])
    assert rules.result(markers, root)["at"] == f"{OTHER_SOURCE}:1"


def test_module_gate_discovery(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    from vellum_tools.ignite import modules
    from vellum_tools.modules import sync

    declarations = {
        name: family
        for path in (REPO / "ignite/checks").glob("*.toml")
        for name, family in tomllib.loads(path.read_text()).get("family", {}).items()
    }
    assert declarations["pytest"]["gate_skip_under"] == ["modules", "engine/cards"]
    assert declarations["module"]["gate_inputs_run_on_replay"]
    assert "{stage}" in declarations["module"]["list"]
    root: Path = tmp_path / "checkout"
    directory = root / "modules"
    directory.mkdir(parents=True)
    api = root / "engine/crates/vellum_module"
    api.mkdir(parents=True)
    (api / "Cargo.toml").write_text('[package]\nname = "vellum_module"\n')
    (root / "Cargo.toml").write_text('[workspace]\nmembers = ["modules/*/rules"]\n')
    (root / "Cargo.lock").write_text(
        "".join(
            f'[[package]]\nname = "vellum_module_{name}_rules"\nversion = "1"\n'
            for name in ("demo", "other")
        )
    )
    for name in ("demo", "other"):
        sync.scaffold(directory, name, ("rules",))
    (root / "data").mkdir()
    (root / "data/modules.json").write_text(
        '{"legacy_built_in":[],"core":[],"main_menu":[],"on_by_default":[],"switched_off":[]}'
    )
    modules.git(root, "init", "-q")

    def commit(message: str) -> str:
        modules.git(root, "add", ".")
        modules.git(
            root,
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            message,
        )
        return modules.git(root, "rev-parse", "HEAD").strip()

    base = commit("test: base")
    (directory / "other/rules/src/lib.rs").write_text("// concurrent edit\n")
    staging = commit("test: advance staging")
    modules.git(root, "checkout", "--detach", base)
    (directory / "demo/rules/src/lib.rs").write_text("// edited\n")
    commit("test: edit demo")
    monkeypatch.setenv("IGNITE_BASE", staging)
    assert [c.check for c in modules.listing(root, "gate")] == [
        "module:boundary",
        "module:demo:rules:test",
    ]
    assert [c.check for c in modules.listing(root, "candidate")] == ["module:boundary"]
    assert [c.check for c in modules.outside_listing(root)] == [
        "module-outside:demo",
        "module-outside:other",
    ]
    (directory / "registry/rules/src/lib.rs").write_text("// stale\n")
    with pytest.raises(ValueError, match="stale generated registry"):
        modules.listing(root, "gate")
    monkeypatch.delenv("IGNITE_BASE")
    with pytest.raises(modules.Incomplete, match="IGNITE_BASE"):
        modules.listing(root, "gate")
