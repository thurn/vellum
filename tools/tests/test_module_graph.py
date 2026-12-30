"""Small locked Cargo graphs exercise the boundary without building a workspace."""

import shutil
import subprocess
import sys
from pathlib import Path

import pytest

from vellum_tools import module_idle, paths
from vellum_tools.modules import determinism, graph, manifest, sync, uncapped

ON_WINDOWS: bool = sys.platform == "win32"
API = "vellum_module_client"
MODULE = "vellum_module_sample_client"
RULES = "vellum_module_sample_rules"
REGISTRY = "vellum_module_registry_client"
SOURCE = "registry+https://example.org/index"
TARGET = "aarch64-apple-darwin"
HOST = "x86_64-unknown-linux-gnu"
PATHS: dict[str, str] = {
    API: "client/crates/vellum_module_client",
    API + "_testing": "client/crates/vellum_module_client_testing",
    MODULE: "modules/sample/client",
    RULES: "modules/sample/rules",
    REGISTRY: "modules/registry/client",
    "core": "engine/crates/core",
    "consumer": "engine/crates/consumer",
    "vellum_module_other_client": "modules/other/client",
    "vellum_app": "client/crates/vellum_app",
    "vellum_client_cdylib": "client/crates/vellum_client_cdylib",
}

LOCK = """version = 4
[[package]]
name = "core"
version = "1"
[[package]]
name = "vellum_module_client"
version = "1"
dependencies = ["core"]
[[package]]
name = "vellum_module_sample_client"
version = "1"
dependencies = ["vellum_module_client"]
[[package]]
name = "vellum_module_registry_client"
version = "1"
dependencies = ["vellum_module_sample_client"]
"""
ISOLATED = f"""
[[package]]
name = "paint"
version = "1"
source = "{SOURCE}"
checksum = "original"
"""


WITH_PAINT: str = (
    LOCK.replace('["vellum_module_client"]', '["vellum_module_client", "paint"]')
    + ISOLATED
)


def workspace(root: Path, lock: str) -> Path:
    root.mkdir()
    (root / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["engine/crates/*", "client/crates/*", "modules/*/*"]\n'
    )
    (root / "Cargo.lock").write_text(lock)
    for package in manifest.table(root / "Cargo.lock")["package"]:
        name = package["name"]
        if name in PATHS:
            crate = root / PATHS[name]
            (crate / "src").mkdir(parents=True)
            (crate / "Cargo.toml").write_text(f'[package]\nname = "{name}"\n')
            (crate / "src/lib.rs").write_text("fn original() {}")
    return root


def edge(child: str, kind: str | None = None) -> graph.Row:
    return {
        "name": "innocent_alias",
        "pkg": child,
        "dep_kinds": [{"kind": kind, "target": "cfg(windows)"}],
    }


def fixture_graph(root: Path, policy: graph.Policy) -> graph.Graph:
    packages: list[graph.Row] = []
    nodes: list[graph.Row] = []
    members: list[str] = []
    for row in manifest.table(root / "Cargo.lock")["package"]:
        name = row["name"]
        if name in PATHS:
            members.append(name)
        packages.append(
            {
                "id": name,
                "name": name,
                "version": row["version"],
                "manifest_path": str(root / PATHS.get(name, "external") / "Cargo.toml"),
                "source": row.get("source"),
                "dependencies": [],
            }
        )
        nodes.append(
            {
                "id": name,
                "features": [],
                "deps": [edge(dep) for dep in row.get("dependencies", [])],
            }
        )
    metadata = {
        "packages": packages,
        "workspace_members": members,
        "resolve": {"nodes": nodes},
    }
    result = graph.Graph(metadata, {}, {})
    for target in policy.targets:
        result.trees[target] = {
            (side, f"core v1 ({root}/engine/crates/core)"): "std"
            for side in ("host", "target")
        }
        result.units[target] = [
            {
                "pkg_id": f"path+{root.as_uri()}/engine/crates/core#1",
                "profile": {"opt_level": "1"},
                "platform": target,
                "target": {"kind": ["lib"], "name": "core"},
                "mode": "build",
                "features": ["std"],
            }
        ]
    return result


def node(data: graph.Graph, name: str) -> graph.Row:
    return next(n for n in data.metadata["resolve"]["nodes"] if n["id"] == name)


def run_check(
    tmp_path: Path,
    lock: str,
    reader: graph.Reader = fixture_graph,
    policy: graph.Policy = graph.Policy(),
) -> None:
    base: Path = workspace(tmp_path / "base", LOCK)
    proposed = workspace(tmp_path / "proposed", lock)
    graph.check(
        base, proposed, "sample", cache=tmp_path / "facts", reader=reader, policy=policy
    )


def extra(name: str) -> str:
    return f'\n[[package]]\nname = "{name}"\nversion = "1"\n'


def test_isolated_client_dependency(tmp_path: Path) -> None:
    run_check(tmp_path, WITH_PAINT)


@pytest.mark.parametrize(
    "dest,kind",
    [
        ("core", None),
        (API, "build"),
        (API + "_testing", None),
        ("vellum_module_other_client", "dev"),
        (REGISTRY, None),
    ],
)
def test_resolved_alias_cannot_hide_an_edge(
    tmp_path: Path, dest: str, kind: str | None
) -> None:
    def reader(root: Path, policy: graph.Policy) -> graph.Graph:
        data = fixture_graph(root, policy)
        node(data, MODULE)["deps"] = [edge(dest, kind)]
        return data

    lock = LOCK.replace('["vellum_module_client"]', f'["{dest}"]')
    if dest not in ("core", API, REGISTRY):
        lock += extra(dest)
    root = workspace(tmp_path / "root", lock)
    with pytest.raises(ValueError, match=f"prohibited .*{PATHS[dest]}"):
        graph.check(root, root, "sample", cache=tmp_path / "cache", reader=reader)


def test_dev_api_is_allowed_only_in_tests(tmp_path: Path) -> None:
    def reader(root: Path, policy: graph.Policy) -> graph.Graph:
        data = fixture_graph(root, policy)
        node(data, MODULE)["deps"] = [edge(API + "_testing", "dev")]
        return data

    lock = LOCK.replace('["vellum_module_client"]', '["vellum_module_client_testing"]')
    root = workspace(tmp_path / "root", lock + extra(API + "_testing"))
    graph.check(root, root, "sample", cache=tmp_path / "cache", reader=reader)


@pytest.mark.parametrize("owner", ["core", "vellum_app", "vellum_client_cdylib"])
def test_only_final_assembly_links_registry(tmp_path: Path, owner: str) -> None:
    lock = LOCK if owner == "core" else LOCK + extra(owner)
    header = f'name = "{owner}"'
    lock = lock.replace(header, header + f'\ndependencies = ["{REGISTRY}"]')
    root = workspace(tmp_path / "root", lock)
    if owner == "core":
        with pytest.raises(
            ValueError, match="prohibited normal dependency on modules/registry"
        ):
            graph.check(
                root, root, "sample", cache=tmp_path / "cache", reader=fixture_graph
            )
    else:
        graph.check(
            root, root, "sample", cache=tmp_path / "cache", reader=fixture_graph
        )


def test_module_idle_rejects_transitive_registry_edge(tmp_path: Path) -> None:
    # The final assembly may link the registry. A core package may not reach it
    # through that assembly, even through a renamed, platform-specific edge.
    lock = LOCK + extra("vellum_app") + f'dependencies = ["{REGISTRY}"]\n'
    clean = workspace(tmp_path / "clean", lock)
    assert (
        module_idle.module_paths(
            clean,
            fixture_graph(clean, graph.Policy()).metadata,
            graph.lock_packages(manifest.table(clean / "Cargo.lock")),
        )
        == []
    )

    lock += extra("consumer") + 'dependencies = ["vellum_app"]\n'
    dirty = workspace(tmp_path / "dirty", lock)
    assert module_idle.module_paths(
        dirty,
        fixture_graph(dirty, graph.Policy()).metadata,
        graph.lock_packages(manifest.table(dirty / "Cargo.lock")),
    ) == [f"module-idle/registry-dependency: consumer -> vellum_app -> {REGISTRY}"]


def test_module_idle_rejects_core_dependency_on_module_without_registry(
    tmp_path: Path,
) -> None:
    # Cargo.lock records this edge even when Cargo declares it only for tests.
    lock = LOCK + extra("consumer") + f'dependencies = ["{MODULE}"]\n'
    dirty = workspace(tmp_path / "dirty", lock)
    assert module_idle.module_paths(
        dirty,
        fixture_graph(dirty, graph.Policy()).metadata,
        graph.lock_packages(manifest.table(dirty / "Cargo.lock")),
    ) == [f"module-idle/module-dependency: consumer -> {MODULE}"]


@pytest.fixture
def idle_sources(tmp_path: Path) -> Path:
    for path, names in module_idle.RUNTIME_TYPES.items():
        source = tmp_path / path
        source.parent.mkdir(parents=True, exist_ok=True)
        source.write_text(
            "".join(f"struct {name} {{ value: u32 }}\n" for name in names)
        )
    (tmp_path / module_idle.STATE).write_text(
        "struct State<L> { value: L }\n"
        "const _: () = { assert!(size_of::<State<Small>>() == 21_608); };\n"
    )
    (tmp_path / module_idle.LAYOUT).write_text(
        "struct Small;\nimpl Layout for Small {\n    type Hooks = ();\n}\n"
    )
    contract = tmp_path / module_idle.LAYOUT_TEST
    contract.parent.mkdir(parents=True)
    contract.write_text(
        "fn layout_contract() { assert_eq!(size_of::<State<Small>>(), 21_608); }\n"
    )
    return tmp_path


def test_module_idle_accepts_runtime_data_and_unit_hooks(idle_sources: Path) -> None:
    frame = idle_sources / "client/crates/kit_frame/src/frame.rs"
    frame.write_text("struct Frame { view: PlayerView }\n// registry: Modes\n")
    assert module_idle.check_source(idle_sources) == []


@pytest.mark.parametrize(
    "path,before,after,rule",
    [
        (
            module_idle.STATE,
            "value: L",
            "pending: Option<SetupInput<'static>>",
            "retained-setup",
        ),
        (
            "client/crates/kit_frame/src/frame.rs",
            "value: u32",
            "catalog: Option<&'static Modes>",
            "retained-setup",
        ),
        (
            "client/crates/kit_frame/src/frame.rs",
            "struct Frame { value: u32 }",
            "use crate::Modes as Catalog;\nstruct Frame { other: Catalog }",
            "retained-setup",
        ),
        (module_idle.LAYOUT, "Hooks = ()", "Hooks = usize", "small-hooks"),
        (module_idle.STATE, "value: L", "hooks: u32", "small-hooks"),
        (module_idle.STATE, "== 21_608", "== 21_680", "small-size"),
        (module_idle.LAYOUT_TEST, ", 21_608", ", 21_680", "small-size"),
    ],
)
def test_module_idle_source_violations_name_the_rule(
    idle_sources: Path, path: str, before: str, after: str, rule: str
) -> None:
    source = idle_sources / path
    source.write_text(source.read_text().replace(before, after))
    problems = module_idle.check_source(idle_sources)
    assert len(problems) == 1
    assert problems[0].startswith(f"{path}:")
    assert f"module-idle/{rule}:" in problems[0]


def test_inactive_path_alias_uses_canonical_destination(tmp_path: Path) -> None:
    def reader(root: Path, policy: graph.Policy) -> graph.Graph:
        data = fixture_graph(root, policy)
        package = next(p for p in data.metadata["packages"] if p["id"] == MODULE)
        package["dependencies"].append(
            {
                "name": "core",
                "rename": API,
                "path": str(root / PATHS[API] / "../../../engine/crates/core"),
                "kind": "dev",
                "optional": True,
                "target": "cfg(windows)",
            }
        )
        return data

    with pytest.raises(
        ValueError, match="prohibited dev dependency on engine/crates/core"
    ):
        run_check(tmp_path, LOCK, reader)


def test_rules_reviews_include_the_transitive_closure(tmp_path: Path) -> None:
    lock = LOCK + extra(RULES) + 'dependencies = ["paint"]\n' + ISOLATED
    lock += 'dependencies = ["ink"]\n' + extra("ink") + f'source = "{SOURCE}"\n'
    root = workspace(tmp_path / "root", lock)
    review = root / graph.REVIEW_FILE
    review.parent.mkdir()
    for package in ("paint", "ink"):
        with review.open("a", encoding="utf-8") as out:
            out.write(
                f'[[package]]\nname = "{package}"\nversion = "1"\n'
                f'source = "{SOURCE}"\nfeatures = []\n'
            )
    ink, paint = graph.reviews(root)
    for approvals, missing in [((), "paint"), ((paint,), "ink")]:
        with pytest.raises(
            ValueError, match=f"unreviewed rules dependency .*{missing}"
        ):
            graph.check(
                root,
                root,
                "sample",
                cache=tmp_path / "cache",
                reader=fixture_graph,
                policy=graph.Policy(reviewed=approvals),
            )
    graph.check(
        root,
        root,
        "sample",
        cache=tmp_path / "cache",
        reader=fixture_graph,
        policy=graph.Policy(reviewed=(paint, ink)),
    )


@pytest.fixture
def lint_workspace(tmp_path: Path) -> Path:
    toolchain = paths.REPO / "rust-toolchain.toml"
    (tmp_path / toolchain.name).write_bytes(toolchain.read_bytes())
    modules = tmp_path / "modules"
    modules.mkdir()
    (tmp_path / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["modules/demo/*"]\nresolver = "3"\n'
        '[workspace.lints.rust]\nunsafe_code = "deny"\n'
    )
    for role in manifest.ROLES:
        crate = modules / "demo" / role
        (crate / "src").mkdir(parents=True)
        (crate / "src/lib.rs").touch()
        (crate / "Cargo.toml").write_text(
            f'[package]\nname = "{role}_demo"\nversion = "0.1.0"\nedition = "2024"\n'
            + sync.scaffold_lints(role, modules)
        )
    subprocess.run(
        ["cargo", "generate-lockfile", "--offline"], cwd=tmp_path, check=True
    )
    return tmp_path


@pytest.mark.parametrize(
    "imported, expression, diagnostic",
    [
        ("std::time::Instant", "Api::now()", "method `std::time::Instant::now`"),
        ("std::fs", 'Api::read(".")', "method `std::fs::read`"),
        (
            "std::net::TcpStream",
            'Api::connect("127.0.0.1:0")',
            "method `std::net::TcpStream::connect`",
        ),
        (
            "std::hash::RandomState",
            "Api::new()",
            "method `std::hash::RandomState::new`",
        ),
        (
            "std::collections::HashMap",
            "Api::<u8, u8>::new().keys().count()",
            "type `std::collections::HashMap`",
        ),
    ],
)
def test_rules_lint_resolves_aliases(
    lint_workspace: Path, imported: str, expression: str, diagnostic: str
) -> None:
    source = f"use {imported} as Api;\n"
    source += f"pub fn probe() {{ let _ = {expression}; }}\n"
    for role in manifest.ROLES:
        (lint_workspace / f"modules/demo/{role}/src/lib.rs").write_text(source)
    config = paths.REPO / "modules/clippy.toml"
    result = determinism.lint(lint_workspace, ["rules_demo"], config)
    assert result.returncode != 0
    assert f"use of a disallowed {diagnostic}" in result.stderr, result.stderr
    client = determinism.lint(lint_workspace, ["client_demo"], config)
    assert client.returncode == 0, client.stderr


def test_rules_lint_cannot_be_relaxed(lint_workspace: Path) -> None:
    source = lint_workspace / "modules/demo/rules/src/lib.rs"
    config = paths.REPO / "modules/clippy.toml"
    source.write_text("pub fn ordered() -> u8 { 1 }\n")
    clean = determinism.lint(lint_workspace, ["rules_demo"], config)
    assert clean.returncode == 0, clean.stderr
    source.write_text(
        "#![cfg_attr(all(), allow(clippy::disallowed_methods))]\n"
        "pub fn clock() { let _ = std::time::Instant::now(); }\n"
    )
    relaxed = determinism.lint(lint_workspace, ["rules_demo"], config)
    assert relaxed.returncode != 0
    assert "E0453" in relaxed.stderr, relaxed.stderr


@pytest.mark.skipif(ON_WINDOWS, reason="Windows lints in its own build")
def test_a_module_cannot_relax_its_lints_in_the_shared_clippy_build(
    lint_workspace: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    (lint_workspace / "modules/demo/rules/src/lib.rs").write_text(
        "#![allow(clippy::disallowed_methods, clippy::disallowed_types)]\n"
        "pub fn clock() { let _ = std::time::Instant::now(); }\n"
    )
    monkeypatch.setenv("RUSTFLAGS", uncapped.CAP)
    config = paths.REPO / "modules/clippy.toml"
    capped = determinism.lint(lint_workspace, ["rules_demo"], config)
    assert "E0453" not in capped.stderr, capped.stderr
    monkeypatch.setenv("RUSTC_WRAPPER", uncapped.__file__)
    monkeypatch.setenv(uncapped.PACKAGE, "rules_demo")
    monkeypatch.setenv(uncapped.NEXT, "")
    # Cargo keeps the capped result, whose unit has the same hash.
    shutil.rmtree(lint_workspace / "target")
    relaxed = determinism.lint(lint_workspace, ["rules_demo"], config)
    assert relaxed.returncode != 0
    assert "E0453" in relaxed.stderr, relaxed.stderr


@pytest.mark.parametrize("change", ["host", "target", "profile", "missing unit"])
def test_builds_are_compared_by_target_and_side(tmp_path: Path, change: str) -> None:
    def reader(root: Path, policy: graph.Policy) -> graph.Graph:
        data = fixture_graph(root, policy)
        if root.name == "proposed":
            if change == "profile":
                data.units[TARGET][0]["profile"]["opt_level"] = "3"
            elif change == "missing unit":
                data.units[TARGET][0]["platform"] = None
            else:
                data.trees[TARGET][
                    change, f"core v1 ({root}/engine/crates/core)"
                ] = "extra,std"
        return data

    message = {
        "profile": "changed build unit",
        "missing unit": "changed core unit",
    }.get(change, f"{change} features changed")
    with pytest.raises(ValueError, match=f"{TARGET}: {message}"):
        run_check(
            tmp_path, LOCK + extra(RULES), reader, graph.Policy(targets=(HOST, TARGET))
        )


@pytest.mark.parametrize(
    "lock",
    [
        LOCK + ISOLATED,
        LOCK.replace('version = "1"', 'version = "2"', 1),
        LOCK.replace('["core"]', '["core", "paint"]') + ISOLATED,
    ],
)
def test_unrelated_lock_edit(tmp_path: Path, lock: str) -> None:
    with pytest.raises(ValueError, match="unrelated Cargo.lock changes"):
        run_check(tmp_path, lock)


def test_cached_facts_follow_inputs_across_worktrees(tmp_path: Path) -> None:
    reads: list[str] = []

    def reader(root: Path, policy: graph.Policy) -> graph.Graph:
        reads.append(root.name)
        return fixture_graph(root, policy)

    base: Path = workspace(tmp_path / "base", LOCK)
    new: Path = workspace(tmp_path / "new", LOCK)

    def check(policy: graph.Policy = graph.Policy()) -> None:
        graph.check(
            base, new, "sample", cache=tmp_path / "cache", reader=reader, policy=policy
        )

    check()
    crate = new / PATHS[MODULE]
    (crate / "src/lib.rs").write_text("fn edited() {}")
    check()
    assert reads == ["base"]
    (crate / "Cargo.toml").write_text(
        '[package]\nname = "vellum_module_sample_client"\n[features]\nui = []'
    )
    check()
    assert reads == ["base", "new"]
    (new / "Cargo.lock").write_text(WITH_PAINT)
    check()
    assert reads == ["base", "new", "new"]
    check(graph.Policy(features=("ui",)))
    check(graph.Policy(targets=(TARGET,)))
    check(graph.Policy(assemblies=()))
    assert reads[3:] == ["base", "new"] * 3
    (new / "Cargo.lock").write_text(LOCK + ISOLATED)
    with pytest.raises(ValueError, match="unrelated Cargo.lock"):
        check()


def test_incomplete_resolution_is_never_saved(tmp_path: Path) -> None:
    def reader(root: Path, policy: graph.Policy) -> graph.Graph:
        data = fixture_graph(root, policy)
        data.metadata["resolve"]["nodes"].pop()
        return data

    with pytest.raises(ValueError, match="incomplete locked Cargo resolution"):
        run_check(tmp_path, LOCK, reader)
    assert not list((tmp_path / "facts").glob("*.json"))


def test_changed_private_lock_cannot_reuse_a_passing_graph(tmp_path: Path) -> None:
    base = workspace(tmp_path / "base", WITH_PAINT)
    new = workspace(tmp_path / "new", WITH_PAINT)

    def reader(root: Path, policy: graph.Policy) -> graph.Graph:
        data = fixture_graph(root, policy)
        for tree in data.trees.values():
            if 'version = "2"' in (root / "Cargo.lock").read_text():
                tree["host", f"core v1 ({root}/engine/crates/core)"] = "extra"
        return data

    graph.check(base, new, "sample", cache=tmp_path / "cache", reader=reader)
    (new / "Cargo.lock").write_text(
        WITH_PAINT.replace(
            'name = "paint"\nversion = "1"', 'name = "paint"\nversion = "2"'
        )
    )
    with pytest.raises(ValueError, match="host features changed"):
        graph.check(base, new, "sample", cache=tmp_path / "cache", reader=reader)


def test_private_features_can_change(tmp_path: Path) -> None:
    base = workspace(tmp_path / "base", WITH_PAINT)
    new = workspace(tmp_path / "new", WITH_PAINT)
    (new / PATHS[MODULE] / "Cargo.toml").write_text(
        '[dependencies.paint]\nfeatures = ["rgb"]'
    )

    def reader(root: Path, policy: graph.Policy) -> graph.Graph:
        data = fixture_graph(root, policy)
        for target, tree in data.trees.items():
            value = "rgb" if root.name == "new" else ""
            tree["target", "paint v1"] = value
            data.units[target].append(
                dict(
                    data.units[target][0], pkg_id=f"{SOURCE}#paint@1", features=[value]
                )
            )
        return data

    graph.check(base, new, "sample", cache=tmp_path / "cache", reader=reader)


def test_checksum_of_an_existing_private_dependency_is_immutable(
    tmp_path: Path,
) -> None:
    base = workspace(tmp_path / "base", WITH_PAINT)
    new = workspace(tmp_path / "new", WITH_PAINT.replace("original", "changed"))
    with pytest.raises(ValueError, match="checksum change for paint"):
        graph.check(base, new, "sample", cache=tmp_path / "cache", reader=fixture_graph)


def test_missing_target_data_is_incomplete(tmp_path: Path) -> None:
    def reader(root: Path, policy: graph.Policy) -> graph.Graph:
        data = fixture_graph(root, policy)
        del data.trees[TARGET]
        return data

    with pytest.raises(ValueError, match=f"{TARGET}: incomplete feature or unit graph"):
        run_check(tmp_path, LOCK, reader, graph.Policy(targets=(HOST, TARGET)))


def test_only_the_recovery_library_can_link_the_final_app() -> None:
    app = PATHS["vellum_app"]
    smoke = PATHS["vellum_client_cdylib"]
    policy = graph.Policy()
    graph.check_local(smoke, app, None, policy)
    with pytest.raises(ValueError, match="dependency on final assembly"):
        graph.check_local(app, smoke, None, policy)
    for owner, kind in [(PATHS["core"], None), (smoke, "dev"), (smoke, "build")]:
        with pytest.raises(ValueError, match="dependency on final assembly"):
            graph.check_local(owner, app, kind, policy)
