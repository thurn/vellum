"""The adapter for the Rust families of `ignite/checks/rust.toml` that cargo-nextest does not
run: clippy, formatting, doctests, the `allocations` binaries, the card-text check and the
card-scenarios check (`card_scenarios.py`).

`python -m vellum_tools.ignite.rust <family> list` prints the family's checks, and
`python -m vellum_tools.ignite.rust <family> run <check>...` runs those named and reports one
result per check (`vellum_tools.ignite.report`). `clippy build` makes the `clippy` build product
with the same flags as the clippy run, so the run compiles nothing the product built.

Every family but card-text and card-scenarios has one check per workspace package, `<family>:<package>`, whose
own input is `crate:<package>` (or, for formatting, the package's directory). A package that
compiles a target from another package's directory has `crate:<that package>` too. The packages with
a family of their own, `vellum_link_iroh` and `vellum_test_relay`, are in none of them: a cold
build of their iroh dependencies alone outlasts a check.
"""

from __future__ import annotations

import json
import os
import platform
import re
import subprocess
import sys
import tomllib
from collections.abc import Callable, Iterable, Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from .. import paths, workspace
from . import Listed, Result, listed, report

# The packages the families leave out: their iroh dependencies' cold build alone outlasts a check.
LEFT_OUT: tuple[str, ...] = paths.NIGHTLY_PACKAGES
# Clippy also checks packages that the default test build leaves out, but `LEFT_OUT`.

# Clippy's own target and build directory, relative to `engine/`, where the Clippy of both sides
# runs (`paths.CLIPPY_TARGET` says why it has its own). Cargo reads a `--config` path relative to
# the directory it runs in. Without the build directory, `build-dir` in `engine/.cargo/config.toml`
# would put clippy's units in the build directory the builds share.
#
# `clippy` and `client-clippy` share this directory, so the engine crates that the client uses are
# checked once for both. A unit is shared only when Cargo gives it the same hash, so both commands
# run in the same directory with the same `--config` settings. Each family had its own directory
# and profile settings until December 2026, and a landing that ran both checked about 170 of the
# engine's units twice.
CLIPPY_TARGET = "target/clippy"

# Clippy with every lint capped at a warning. The workspace denies every warning
# (`[workspace.lints.rust] warnings = "deny"` in the root `Cargo.toml`), so without the cap a lint
# fails its crate's unit, cargo keeps no result for it, and the run after the `clippy` product
# would compile that crate again. Capped, every unit succeeds and cargo replays its cached
# warnings on the next run, which reads each workspace package's warning as that package's
# failure. A type error is still an error, and fails the product's build.
# Targets that set their own rustflags in .cargo/config.toml override build.rustflags.
#
# `lint_only` leaves out what a build needs and no lint reads: the crates with which `app_client`'s
# build script converts stories (client/crates/app_client/build.rs), and the set crates that
# `vellum_cards` lists in its registry (its `Cargo.toml`). The `clippy` family names it as its
# `build_cfg`, so that a check does not hash what its build leaves out.
CLIPPY_FLAGS: str = (
    "target.x86_64-pc-windows-msvc.rustflags"
    if sys.platform == "win32"
    else (
        "target.x86_64-unknown-linux-gnu.rustflags"
        if sys.platform == "linux" and platform.machine() in ("x86_64", "AMD64")
        else "build.rustflags"
    )
)


# Clippy runs as `cargo check` with `clippy-driver` as the workspace wrapper, which is all that
# `cargo clippy` does, so that the wrapper's path can be chosen. Cargo mixes that path into the
# hash of every workspace package's unit (checked with Cargo 1.98: `cargo check` with the
# toolchain's driver as the wrapper gave `cargo clippy`'s hash, and with the same driver under
# another path gave another hash). `cargo clippy` names the driver inside the rustup toolchain,
# under `RUSTUP_HOME`, which is `/home/<user>/.rustup` on cygnus and another folder in a cloud
# container. So no container ever reused a workspace unit of the cloud pack's clippy builds:
# in the seven days to 2026-12-19, their first clippy builds spent 11.9 core-hours on units
# under a changed hash. Rustup's proxy in `$CARGO_HOME/bin` runs the same driver, and Ignite
# gives the pack's builds and a container's the same `CARGO_HOME` path (`cloud_pack.py`), so
# both get the same hashes.
def _clippy_prefix(env: Mapping[str, str] = os.environ) -> list[str]:
    """`cargo check` with rustup's `clippy-driver` proxy in `CARGO_HOME` as the workspace
    wrapper, or `cargo clippy` where that proxy is missing (a toolchain rustup does not
    manage). `CARGO_HOME` is used as given, never resolved, since the pack's is a symlink.
    """
    home = env.get("CARGO_HOME") or str(Path.home() / ".cargo")
    driver = (
        Path(home) / "bin" / f"clippy-driver{'.exe' if sys.platform == 'win32' else ''}"
    )
    if not driver.is_file() or "'" in str(driver):
        return ["cargo", "clippy", "--locked"]
    # A TOML literal string, so that a Windows path needs no escapes.
    wrapper = f"build.rustc-workspace-wrapper='{driver}'"
    return ["cargo", "check", "--locked", "--config", wrapper]


_CLIPPY_PREFIX: list[str] = _clippy_prefix()


# The scopes and the commands built from them are functions, not constants: they list the
# workspace's members, so a constant here made every card file an input of every test that
# reaches this module (see `vellum_tools.workspace`).
def engine_scope() -> list[str]:
    """Core engine roots only. Module roles and registries have separate checks."""
    return workspace.side_scope(paths.ENGINE, exclude=LEFT_OUT, include_apps=False)


# Clippy checks workspace targets without codegen, but Cargo still compiles proc-macros,
# build scripts, and their dependencies (such as `ctt-*`/`zstd-sys` C/C++ build scripts) under
# `[profile.dev]`.
# Disabling debuginfo and optimization here keeps lint coverage identical while cutting CPU;
# card-store build-script crates stay at opt-level 1 so the 50 `cards_*` scripts stay fast.
# `"*"` matches only packages outside the workspace, so the engine's packages, which the root
# `Cargo.toml` builds at opt-level 1 in `dev`, are named too.
def _clippy_suffix() -> list[str]:
    """What follows the scope in a Clippy command."""
    opt0 = [
        *str(
            '"*" app_client vellum_inspect ctt ctt-astcenc ctt-bc7f ctt-etcpak '
            "fast_image_resize fearless_simd half miniz_oxide"
        ).split(),
        *(
            name
            for name in workspace.side_packages(paths.ENGINE)
            if name not in ("vellum_card_build", "vellum_card_store")
        ),
    ]
    config = [
        f'{CLIPPY_FLAGS}=["--cap-lints=warn", "--cfg=lint_only"]',
        "profile.dev.debug=0",
        *(f"profile.dev.package.{p}.opt-level=0" for p in opt0),
        *(
            f"profile.dev.package.{p}.opt-level=1"
            for p in ("vellum_card_build", "vellum_card_store", "serde_json")
        ),
    ]
    return [
        "--all-targets",
        *paths.own_target_args(Path(CLIPPY_TARGET)),
        *[arg for setting in config for arg in ("--config", setting)],
    ]


def clippy() -> list[str]:
    """The `clippy` family's command over the whole engine side."""
    return [*_CLIPPY_PREFIX, *engine_scope(), *_clippy_suffix()]


def client_clippy() -> list[str]:
    """The `client-clippy` family's command over the whole client side."""
    return [*_CLIPPY_PREFIX, *workspace.client_scope(), *_clippy_suffix()]


def clippy_command(
    scope: Sequence[str] = (),
    *,
    client: bool = False,
    env: Mapping[str, str] | None = None,
) -> list[str]:
    """`cargo clippy` for `scope` (Cargo's `-p` or `--workspace --exclude` arguments),
    or the whole side when `scope` is empty."""
    selected = list(scope) or (workspace.client_scope() if client else engine_scope())
    prefix = _CLIPPY_PREFIX if env is None else _clippy_prefix(env)
    return [*prefix, *selected, *_clippy_suffix()]


def clippy_env(*, client: bool = False) -> dict[str, str] | None:
    """The environment of a Clippy command. The client's runs in `engine/`, where Cargo does not
    read `client/.cargo/config.toml`, so it is given that file's fixed `VELLUM_COMMIT` here.
    Without it, `vellum_client`'s build script would stamp each new commit and rebuild.
    """
    if not client:
        return None
    config = tomllib.loads((paths.REPO / "client/.cargo/config.toml").read_text())
    return {**config["env"], **os.environ}


# The engine-scenario product builds in the test profile, whose binaries land in target/debug.
SCENARIO_PROGRAM = "engine/target/debug/vellum_scenario"


# A Markdown code fence in a `///` or `//!` doc comment, and the tags after its backticks.
DOC_FENCE: re.Pattern[str] = re.compile(r"^\s*//[/!]\s*```\s*(.*?)\s*$")
# The tags that leave a fenced block a doctest rustdoc compiles (`ignore` and other languages,
# such as `text`, do not).
DOCTEST_TAGS: frozenset[str] = frozenset(
    {"", "rust", "compile_fail", "should_panic", "no_run", "test_harness"}
)

# The line that ends each batch of a package's doctests.
TEST_RESULT: re.Pattern[str] = re.compile(r"^test result: (ok|FAILED)\. (\d+) passed")
CARD_API_DOCTEST = "vellum_card_api"
# rustfmt --check's line naming a file that is not formatted.
RUSTFMT_DIFF: re.Pattern[str] = re.compile(
    r"^Diff in (.+?\.rs)(?::(\d+))?(?::| at line (\d+))"
)


@dataclass(frozen=True)
class Package:
    """A workspace package: its name, its directory relative to the checkout, its targets as
    `cargo metadata` describes them, and the other packages whose directories hold the source
    of one of those targets."""

    name: str
    dir: str
    targets: list[dict[str, object]]
    source_packages: tuple[str, ...] = ()
    dependencies: tuple[str, ...] = ()


def packages() -> list[Package]:
    """The engine's packages but `LEFT_OUT`, from `cargo metadata`."""
    run = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"],
        cwd=paths.ENGINE,
        capture_output=True,
        text=True,
        check=True,
    )
    return parse_packages(run.stdout, paths.REPO)


def parse_packages(
    metadata: str, checkout: Path, under: str = "engine"
) -> list[Package]:
    """The packages in `cargo metadata` JSON whose directory is under `under`, a directory
    relative to `checkout` (the engine's or the client's side of the one workspace), with
    directories relative to `checkout`."""
    found: list[Package] = []
    listed_packages = cast(list[dict[str, object]], json.loads(metadata)["packages"])
    dirs = {
        Path(str(p["manifest_path"])).parent: str(p["name"]) for p in listed_packages
    }
    for package in listed_packages:
        name = str(package["name"])
        if name in LEFT_OUT:
            continue
        manifest = Path(str(package["manifest_path"])).parent
        if not manifest.is_relative_to(checkout / under):
            continue
        targets = cast(list[dict[str, object]], package.get("targets") or [])
        # The innermost package directory that holds a target's source owns it. Cargo joins a
        # target's `path` to its package's directory and keeps the `..` in it.
        sources = [Path(os.path.normpath(str(t["src_path"]))) for t in targets]
        owners = {
            next((dirs[d] for d in s.parents if d in dirs), name) for s in sources
        }
        found.append(
            Package(
                name,
                manifest.relative_to(checkout).as_posix(),
                targets,
                tuple(sorted(owners - {name})),
                tuple(
                    sorted(
                        str(d["name"])
                        for d in cast(
                            list[dict[str, object]], package.get("dependencies") or []
                        )
                        if d.get("path")
                    )
                ),
            )
        )
    return sorted(found, key=lambda p: p.name)


def per_package(
    family: str, chosen: Iterable[Package], named: bool = False
) -> list[Listed]:
    """One check per package, over the package and any other it compiles source from. `named` also names the package on the listing line, for a
    family whose products Ignite builds per package."""
    return [
        Listed(
            f"{family}:{p.name}",
            [f"crate:{n}" for n in (p.name, *p.source_packages)],
            p.name if named else "",
        )
        for p in chosen
    ]


def asked(family: str, checks: Iterable[str]) -> list[str]:
    """The names after `<family>:` of the checks named, in order; others are ignored."""
    prefix = f"{family}:"
    return [c.removeprefix(prefix) for c in checks if c.startswith(prefix)]


# Clippy.


@dataclass(frozen=True)
class Embedded:
    """Data that engine packages compile in, as a pattern of `inputs`."""

    pattern: str
    packages: tuple[str, ...]
    # Whether a build script turns the data into Rust, so that an edit can change what the
    # packages that depend on these compile. `include_str!` text cannot.
    generates_code: bool = False


# Data that only these packages compile in. The `clippy` product's `inputs` leave it out: as an
# input there it was one of every package's, so an edit to one message or UI convention rebuilt
# and rechecked the whole engine at the landing gate.
EMBEDDED: tuple[Embedded, ...] = (
    Embedded("data/words/en-US/*.ftl", ("vellum_words",)),
    Embedded("data/words/en-US/*.ftl", ("vellum_messages",), generates_code=True),
    Embedded("data/ui-timing.json", ("vellum_protocol",)),
    Embedded("data/save-breaks.json", ("vellum_session",)),
)


def clippy_list(chosen: Sequence[Package]) -> list[Listed]:
    """One check per package, which also reads the `EMBEDDED` data that its build depends on."""
    by_name: dict[str, Package] = {p.name: p for p in chosen}

    def closure(name: str) -> set[str]:
        found: set[str] = set()
        pending = [name]
        while pending:
            package = by_name.get(pending.pop())
            if package and package.name not in found:
                found.add(package.name)
                pending += [*package.dependencies, *package.source_packages]
        return found

    results: list[Listed] = []
    for package, line in zip(chosen, per_package("clippy", chosen, named=True)):
        own = {package.name, *package.source_packages}
        data = [
            e.pattern
            for e in EMBEDDED
            if set(e.packages) & (closure(package.name) if e.generates_code else own)
        ]
        inputs = [*line.inputs, *dict.fromkeys(data)]
        results.append(Listed(line.check, inputs, line.package))
    return results


def package_name(message: dict[str, object]) -> str:
    """The package a cargo JSON message is about. Its `package_id` is
    `path+file:///.../<dir>#<name>@<version>`, or `...#<version>` when the name is the
    directory's."""
    package_id = str(message.get("package_id") or "")
    location, _, spec = package_id.rpartition("#")
    name, at, _ = spec.partition("@")
    return name if at else location.rstrip("/").rsplit("/", 1)[-1]


def clippy_results(
    output: str,
    wanted: list[str],
    returncode: int,
    *,
    family: str = "clippy",
    directory: str = "engine",
) -> list[Result]:
    """A package warning or error is a failure. A pass needs both an artifact for the
    package and a completed Cargo build, since later targets may still have diagnostics.
    """
    reached: set[str] = set()
    diagnostics: dict[str, list[dict[str, object]]] = {}
    finished = False
    for line in output.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        if not isinstance(message, dict):
            continue
        reason = message.get("reason")
        name = package_name(cast(dict[str, object], message))
        if reason == "compiler-artifact":
            reached.add(name)
        elif reason == "build-finished":
            finished = message.get("success") is True
        elif reason == "compiler-message":
            body = cast(dict[str, object], message.get("message") or {})
            if body.get("level") in ("warning", "error"):
                diagnostics.setdefault(name, []).append(body)
    incomplete = f"cargo clippy exited with status {returncode}"
    if returncode != 0:
        incomplete += " before confirming the package result"
    elif not finished:
        incomplete += " without a successful build-finished message"
    else:
        incomplete += " without reporting an artifact for this package"
    results: list[Result] = []
    for name in wanted:
        check = f"{family}:{name}"
        found = diagnostics.get(name)
        if found:
            results.append(diagnostic_result(check, found, directory))
        elif returncode == 0 and finished and name in reached:
            results.append(Result(check, "pass"))
        else:
            results.append(Result(check, "incomplete", incomplete))
    return results


def diagnostic_result(
    check: str, found: list[dict[str, object]], directory: str
) -> Result:
    """A failure naming the first diagnostic's place, with every diagnostic rendered."""
    spans = cast(list[dict[str, object]], found[0].get("spans") or [])
    primary = next((s for s in spans if s.get("is_primary")), None)
    at = (
        f"{directory}/{primary['file_name']}:{primary['line_start']}" if primary else ""
    )
    rendered = "\n".join(
        str(d.get("rendered") or d.get("message")).rstrip() for d in found
    )
    return Result(check, "fail", rendered, at)


def clippy_fix_command(checks: list[str], *, family: str = "clippy") -> list[str]:
    """`clippy_command` for the packages of `checks`, applying the fixes that the compiler
    marks as safe for a machine to apply. It runs `cargo clippy` and no other wrapper: the
    command of `clippy_command` with `check` changed to `fix` ran no Clippy lints."""
    scope = [arg for name in asked(family, checks) for arg in ("-p", name)]
    fix = ["cargo", "clippy", "--locked", "--fix", "--allow-dirty", "--allow-staged"]
    return [*fix, *scope, *_clippy_suffix()]


def clippy_fix(
    checks: list[str], *, family: str = "clippy", client: bool = False
) -> int:
    """Fixes what it can in the packages of `family`'s `checks`, for `[format] fixes` in
    `ignite.toml`. With none of its checks named, it runs nothing."""
    if not asked(family, checks):
        return 0
    return subprocess.run(
        clippy_fix_command(checks, family=family),
        cwd=paths.ENGINE,
        env=clippy_env(client=client),
        check=False,
    ).returncode


def clippy_build(scope: Sequence[str] = ()) -> int:
    return subprocess.run(
        clippy_command(scope), cwd=paths.ENGINE, check=False
    ).returncode


def clippy_run(
    checks: list[str],
    *,
    command: list[str] | None = None,
    workspace: Path = paths.ENGINE,
    family: str = "clippy",
    client: bool = False,
) -> list[Result]:
    wanted = asked(family, checks)
    if not wanted:
        return []
    if command is None:
        scope = [arg for name in wanted for arg in ("-p", name)]
        command = clippy_command(scope, client=client)
    run = subprocess.run(
        [*command, "--message-format=json"],
        cwd=paths.ENGINE,
        env=clippy_env(client=client),
        stdout=subprocess.PIPE,
        text=True,
        errors="replace",
        check=False,
    )
    results = clippy_results(
        run.stdout,
        wanted,
        run.returncode,
        family=family,
        directory=workspace.relative_to(paths.REPO).as_posix(),
    )
    # Cargo's stderr reaches the runner log directly. Keep the end of its JSON stream
    # when results are missing, and log diagnostics that otherwise only reach JSONL.
    if any(result.outcome == "incomplete" for result in results) and run.stdout.strip():
        print(run.stdout.rstrip()[-4000:], file=sys.stderr)
    for result in results:
        if result.message:
            print(f"{result.check}: {result.message}", file=sys.stderr)
    return results


# Formatting.


def rust_files(package: Package) -> list[Path]:
    """Every Rust file in `package`'s directory. The card crates' files are reached from no
    crate root (a build script writes their `mod` lines), so `cargo fmt` would miss them.
    """
    root = paths.REPO / package.dir
    return sorted(
        p for p in root.rglob("*.rs") if "target" not in p.relative_to(root).parts
    )


def unformatted(output: str) -> dict[Path, str]:
    """Each file `rustfmt --check` printed a diff for, with its first diff's line."""
    found: dict[Path, str] = {}
    for line in output.splitlines():
        match = RUSTFMT_DIFF.match(line)
        if match:
            found.setdefault(
                Path(match.group(1)), match.group(2) or match.group(3) or "1"
            )
    return found


def format_run(checks: list[str]) -> list[Result]:
    by_name = {p.name: p for p in packages()}
    results: list[Result] = []
    for name in asked("rust-format", checks):
        package = by_name.get(name)
        if package is None:
            continue
        files = rust_files(package)
        run = subprocess.run(
            ["rustfmt", "--check", "--edition", "2024", *map(str, files)],
            cwd=paths.ENGINE,
            capture_output=True,
            text=True,
            errors="replace",
            check=False,
        )
        bad = unformatted(run.stdout)
        check = f"rust-format:{name}"
        if run.returncode == 0:
            results.append(Result(check, "pass"))
        elif bad:
            first, line = next(iter(bad.items()))
            where = first.resolve().relative_to(paths.REPO).as_posix()
            listing = "\n".join(
                p.resolve().relative_to(paths.REPO).as_posix() for p in bad
            )
            message = f"not formatted (run `just fmt`):\n{listing}"
            results.append(Result(check, "fail", message, f"{where}:{line}"))
        else:
            results.append(Result(check, "fail", (run.stderr or run.stdout).strip()))
    return results


# Doctests.


def has_doctest(source: str) -> bool:
    """Whether a Rust source file holds a doc-comment code block that rustdoc compiles."""
    opened = False
    for line in source.splitlines():
        fence = DOC_FENCE.match(line)
        if fence is None:
            continue
        if not opened:
            tags = [t.strip() for t in fence.group(1).split(",")]
            if all(t in DOCTEST_TAGS or t.startswith("edition") for t in tags):
                return True
        opened = not opened
    return False


def documented(package: Package) -> bool:
    """Whether `package`'s library holds a doctest."""
    for target in package.targets:
        if not set(cast(list[str], target.get("kind") or [])) & {"lib", "rlib"}:
            continue
        if not target.get("doctest", True):
            continue
        root = Path(str(target["src_path"])).parent
        return any(
            has_doctest(f.read_text(encoding="utf-8", errors="replace"))
            for f in sorted(root.rglob("*.rs"))
        )
    return False


def doctests_list(chosen: Iterable[Package]) -> list[Listed]:
    checks = []
    for package in chosen:
        if package.name == "vellum_card":
            checks.append(Listed(f"doctests:{CARD_API_DOCTEST}", ["crate:vellum_card"]))
        elif documented(package):
            checks.extend(per_package("doctests", [package]))
    return checks


def doctest_result(output: str, name: str) -> Result | None:
    """The result of one package from the output of `cargo test --doc -p <name>`, or `None` when
    the output holds no `test result:` line. The package prints one `test result:` line for each
    batch of doctests rustdoc compiled (plain tests, then `compile_fail` ones), so it passes only
    if every line is `ok`, and fails if any line is `FAILED`.
    """
    verdicts = [m.groups() for m in map(TEST_RESULT.match, output.splitlines()) if m]
    if not verdicts:
        return None
    check = f"doctests:{name}"
    if any(verdict == "FAILED" for verdict, _ in verdicts):
        return Result(check, "fail", output.strip())
    if name == CARD_API_DOCTEST and not any(int(passed) for _, passed in verdicts):
        return Result(check, "fail", "rustdoc selected no card API tests")
    return Result(check, "pass")


def doctests_run(checks: list[str]) -> list[Result]:
    """Runs each package's doctests in its own `cargo test --doc`. One invocation for several
    packages merged cargo's `Doc-tests <crate>` headers (standard error) with rustdoc's results
    (standard output) in one pipe, where the two streams arrive in no fixed order. Under load a
    header could follow another package's results, so a package's section was empty and its
    check was reported incomplete."""
    results: list[Result] = []
    for name in asked("doctests", checks):
        package = name
        selection = []
        if name == CARD_API_DOCTEST:
            package = "vellum_card"
            selection = ["--", "api_compile_fail.rs"]
        run = subprocess.run(
            [
                "cargo",
                "test",
                "--locked",
                "--no-fail-fast",
                "--doc",
                "-p",
                package,
                *selection,
            ],
            cwd=paths.ENGINE,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            errors="replace",
            check=False,
        )
        result = doctest_result(run.stdout, name)
        if result is not None:
            results.append(result)
    return results


# The `allocations` binaries.


ALLOCATIONS = "allocations"


def has_allocations(package: Package) -> bool:
    return any(
        t.get("name") == ALLOCATIONS and "test" in cast(list[str], t.get("kind") or [])
        for t in package.targets
    )


def allocation_binaries(output: str) -> dict[str, tuple[Path, Path]]:
    """Read each allocation executable and its package directory from Cargo's JSON output."""
    found: dict[str, tuple[Path, Path]] = {}
    for line in output.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        if (
            not isinstance(message, dict)
            or message.get("reason") != "compiler-artifact"
        ):
            continue
        target = cast(dict[str, object], message["target"])
        executable = message.get("executable")
        if (
            target.get("name") == ALLOCATIONS
            and target.get("kind") == ["test"]
            and executable
        ):
            found[package_name(message)] = (
                Path(str(executable)),
                Path(str(message["manifest_path"])).parent,
            )
    return found


def allocations_run(checks: list[str]) -> list[Result]:
    wanted = asked(ALLOCATIONS, checks)
    if not wanted:
        return []
    # Cargo reports the exact executable and its manifest together, including for a fresh
    # artifact from `rust-tests`. Nextest's wider list needed a second metadata lookup for cwd.
    listing = subprocess.run(
        ["cargo", "test", "--locked", "--quiet", "--no-run"]
        + ["--test", ALLOCATIONS, "--message-format", "json-render-diagnostics"]
        + [arg for name in wanted for arg in ("-p", name)],
        cwd=paths.ENGINE,
        capture_output=True,
        text=True,
        check=False,
    )
    if listing.returncode != 0:
        return []
    binaries = allocation_binaries(listing.stdout)
    results: list[Result] = []
    for name in wanted:
        if name not in binaries:
            continue
        binary, directory = binaries[name]
        run = subprocess.run(
            [str(binary)],
            cwd=directory,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            errors="replace",
            check=False,
        )
        outcome = "pass" if run.returncode == 0 else "fail"
        message = "" if run.returncode == 0 else run.stdout.strip()
        results.append(Result(f"{ALLOCATIONS}:{name}", outcome, message))
    return results


# Card text, imported on demand to keep its inputs out of the other Rust families.


def card_text_list(groups: list[str] | None = None) -> list[Listed]:
    from . import card_text

    return card_text.list_checks(groups)


def card_text_run(checks: list[str]) -> list[Result]:
    from . import card_text

    return card_text.run(checks)


# Card scenarios, whose module is imported when the family is listed or run, as card-text's
# modules are.


def card_scenarios_list() -> list[Listed]:
    from . import card_scenarios

    return card_scenarios.card_scenarios_list()


def card_scenarios_names() -> list[Listed]:
    from . import card_scenarios

    return card_scenarios.card_scenarios_names()


def card_scenarios_run(checks: list[str]) -> list[Result]:
    from . import card_scenarios

    return card_scenarios.card_scenarios_run(checks)


# The command line.


LISTS: dict[str, Callable[[], list[Listed]]] = {
    "clippy": lambda: clippy_list(packages()),
    "rust-format": lambda: [
        Listed(f"rust-format:{p.name}", [p.dir]) for p in packages()
    ],
    "doctests": lambda: doctests_list(packages()),
    ALLOCATIONS: lambda: per_package(
        ALLOCATIONS, filter(has_allocations, packages()), named=True
    ),
    "card-text": card_text_list,
    "card-scenarios": card_scenarios_list,
}

RUNS: dict[str, Callable[[list[str]], list[Result]]] = {
    "clippy": clippy_run,
    "rust-format": format_run,
    "doctests": doctests_run,
    ALLOCATIONS: allocations_run,
    "card-text": card_text_run,
    "card-scenarios": card_scenarios_run,
}


def main(args: list[str]) -> int:
    match args:
        case ["clippy", "build", *scope]:
            return clippy_build(scope)
        case ["clippy", "fix", *checks]:
            return clippy_fix(checks)
        case ["card-text", "groups"]:
            from . import card_text

            print(json.dumps(card_text.groups()))
            return 0
        case ["card-text", "list", group, *rest]:
            listed(card_text_list([group, *rest]))
            return 0
        case ["card-scenarios", "names"]:
            listed(card_scenarios_names())
            return 0
        case [family, "list"] if family in LISTS:
            listed(LISTS[family]())
            return 0
        case ["card-scenarios", "run", *checks]:
            results = card_scenarios_run(checks)
            return int(any(r.outcome == "fail" for r in results))
        case [family, "run", *checks] if family in RUNS:
            results = RUNS[family](checks)
            report(results)
            return int(any(r.outcome == "fail" for r in results))
        case _:
            families = ", ".join(LISTS)
            print(
                f"usage: rust.py <family> list | <family> run <check>... | clippy build | clippy fix <check>... | card-scenarios names\n"
                f"families: {families}",
                file=sys.stderr,
            )
            return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
