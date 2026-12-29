"""The Python check families, `black`, `pyre` and `pytest`, over the two Python projects in the
repository: `tools` and `efficiency`. The families are declared in `ignite/checks/python.toml`.

Run from the repository's root as `python -m vellum_tools.ignite.python <verb> <family> ...`:

- `list <family>` prints one JSON line per check: `{"check": "pytest:tools/tests/test_x.py::t",
  "inputs": ["tools/src/vellum_tools/x.py", ...]}`. Each test file also has a check of its own,
  `pytest:tools/tests/test_x.py::pytest-reads`, which fails when the record of run-time reads
  lacks something the file's tests read. The inputs are the paths that check reads, in
  addition to the family's own `inputs` in the manifest.
  A check's name always starts with its family and a colon-free `pytest:<path>::<test>` form, so
  a bare `pytest` or a name without the family prefix is never listed.
- `reads [<project>/<test file>...]` runs the test files named, or both projects' whole suites,
  and adds what they read at run time to `data/pytest-reads.json` (see
  `vellum_tools.ignite.pytest_reads`).
- `run <family> <check>...` runs the checks named and writes one JSON line per check that
  reached a verdict to the file named by `IGNITE_RESULTS`: `{"check", "outcome"}` and, for a
  failure, `at` and `message`. A check the tool ended without judging (a crash of black, a
  pytest collection error) gets no line, so Ignite records it as `incomplete`.

A check is a whole project for `black` and `pyre` (`black:tools`, `pyre:efficiency`), which
cannot check a part of one, and one test for `pytest` (`pytest:<project>/<node id>`).

A pytest test's inputs are its file and the `conftest.py` files that apply to it, every module
that loading those imports (found with `ast`, from `tools/src` or `efficiency/src` and the test
files), and what `data/pytest-reads.json` lists for any of them:

- for a module, the files it reads while it is being imported;
- for a test file, the files its tests read while they run, and the modules they load then: an
  `import` inside a function runs only when the function does.

The reads plugin (`vellum_tools.ignite.pytest_reads`, loaded for every pytest check) notes each
tracked file that a test reads and each module that it loads which is not among its inputs. Such a
test still passes or fails on its own assertions. The results of all tests of its file are marked
`"unkeyed": true`, so that Ignite does not save them under an input hash that leaves the file out,
and the file's `pytest-reads` check fails with the entries to add. In an agent's own tree the
entries are added to the record at once and the check passes. A daemon too old to know the mark
would save such a pass, so for one that does not set `IGNITE_UNKEYED_RESULTS` the tests fail
instead. Following every `import`
inside a function instead, and giving a test every file that any function of a module it reaches
can read, once made nearly all of `engine/`, `data/` and `tools/src` an input of 170 test files:
100 modules import each other in a circle through such imports. On December 23, 2026 those tests
would have been selected by 460 of the day's 623 commits.

`pytest` has no skipped outcome in Ignite's vocabulary, and a skipped test is neither a failure
nor evidence of a regression, so a skipped test (and an expected failure) is reported as a pass
whose message says why. This module is also the pytest plugin that writes those lines
(`-p vellum_tools.ignite.python`).
"""

from __future__ import annotations

import ast
import hashlib
import json
import os
import subprocess
import sys
import tempfile
from collections import defaultdict
from collections.abc import Container, Iterable, Iterator, Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING, Any

from vellum_tools.ignite.names import check_part, decode_part

if TYPE_CHECKING:
    import pytest

RESULTS_ENV = "IGNITE_RESULTS"
# The prefix of a project's node ids in check names, set for the pytest plugin by `run`.
PREFIX_ENV = "IGNITE_PYTEST_PREFIX"
TESTS_DIR = "tests"
CARD_TREE = "engine/cards"
CARD_AUDIT = "tools/tests/test_card_files_audit.py"
FAMILIES = ("black", "pyre", "pytest")
# A run of more tests than this uses pytest-xdist.
PARALLEL_FROM = 8
# The last part of the name of each test file's check of the record of run-time reads.
READS_CHECK = "pytest-reads"
# Set by a daemon that keeps a result marked `"unkeyed": true` out of the result cache.
UNKEYED_ENV = "IGNITE_UNKEYED_RESULTS"
# The class of the command, which is `agent` only for a run in an agent's own tree. A landing's
# gate and tip verification check a commit, so nothing may edit their trees.
CLASS_ENV = "IGNITE_CLASS"
WORKERS = 4
# The longest message a result carries.
MESSAGE_LIMIT = 300


# --- The record of run-time reads (see `vellum_tools.ignite.pytest_reads`) ---

# The record, relative to the repository's root.
RECORD = "data/pytest-reads.json"
# Set by `reads` to the folder where each pytest process writes what it saw.
RECORD_ENV = "IGNITE_RECORD_READS"
# The repository's root, set by the adapter's `run`; without it the plugin asks git.
ROOT_ENV = "IGNITE_REPO_ROOT"


def load_record(root: Path) -> dict[str, list[str]]:
    """The record: each module or test file mapped to the paths it reads. A missing record is
    empty."""
    path = root / RECORD
    if not path.exists():
        return {}
    table = json.loads(path.read_text())
    return {module: list(paths) for module, paths in table["reads"].items()}


def outermost(paths: Iterable[str]) -> list[str]:
    """The paths, sorted, without any that lie inside another: a directory's tree ID already
    covers every file below it."""
    kept: list[str] = []
    for path in sorted(set(paths)):
        if not any(path.startswith(f"{outer}/") for outer in kept):
            kept.append(path)
    return kept


def write_record(root: Path, record: Mapping[str, Iterable[str]]) -> None:
    """Replaces the record in one step, so that a test run beside this one never reads half of
    it."""
    reads = {
        module: outermost(paths) for module, paths in sorted(record.items()) if paths
    }
    text = json.dumps({"reads": reads}, indent=2) + "\n"
    whole = root / f"{RECORD}.{os.getpid()}.tmp"
    whole.write_text(text)
    whole.replace(root / RECORD)


def module_reads(
    record: Mapping[str, Iterable[str]], modules: Iterable[str], exists: Any
) -> set[str]:
    """The paths the record lists for `modules`, keeping only those `exists` accepts, so an
    entry for a deleted file never names an input that cannot be hashed."""
    return {
        path for module in modules for path in record.get(module, ()) if exists(path)
    }


@dataclass(frozen=True)
class Project:
    """A Python project: its folder under the repository's root and its package under `src`."""

    folder: str
    package: str


PROJECTS: tuple[Project, ...] = (
    Project("tools", "vellum_tools"),
    Project("efficiency", "vellum_efficiency"),
)


# --- The import graph ---


def module_name(path: Path, project: Path) -> str | None:
    """The module a .py file under `project` imports as: `pkg.x` for src/pkg/x.py, `tests.test_x`
    for tests/test_x.py; None for any other file."""
    if path.suffix != ".py":
        return None
    parts = list(path.relative_to(project).with_suffix("").parts)
    if parts[0] == "src":
        parts = parts[1:]
    elif parts[0] != TESTS_DIR:
        return None
    if parts and parts[-1] == "__init__":
        parts = parts[:-1]
    return ".".join(parts) or None


def load_time_nodes(tree: ast.AST) -> Iterator[ast.AST]:
    """The nodes of a module that run when it is imported: all but the bodies of functions and of
    `if TYPE_CHECKING:`."""
    todo: list[ast.AST] = [tree]
    while todo:
        node = todo.pop()
        yield node
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
            continue
        if isinstance(node, ast.If) and "TYPE_CHECKING" in ast.unparse(node.test):
            todo.extend(node.orelse)
            continue
        todo.extend(ast.iter_child_nodes(node))


def known_module(name: str, known: Container[str]) -> str:
    """The module of `known` that holds `name`, which is that module or a name in it
    (`pkg.paths.REPO`), or an empty string."""
    while name and name not in known:
        name = name.rpartition(".")[0]
    return name


def known_modules(names: Iterable[str], known: Container[str]) -> set[str]:
    """The modules of `known` that importing `names` loads, with their parent packages."""
    found: set[str] = set()
    for name in names:
        parts = known_module(name, known).split(".")
        for n in range(1, len(parts) + 1):
            if (outer := ".".join(parts[:n])) in known:
                found.add(outer)
    return found


def imported(
    source: str, module: str, package: bool, known: Container[str]
) -> set[str]:
    """The modules of `known` that importing `module`, whose source this is, imports, with their
    parent packages. `package` says whether `module` is a package's `__init__`, which relative
    imports start from."""
    here = module.split(".") if package else module.split(".")[:-1]
    names: set[str] = set()
    for node in load_time_nodes(ast.parse(source)):
        if isinstance(node, ast.Import):
            names.update(a.name for a in node.names)
        elif isinstance(node, ast.ImportFrom):
            if node.level:
                base = here[: len(here) - (node.level - 1)]
                start = ".".join([*base, *([node.module] if node.module else [])])
            else:
                start = node.module or ""
            names.add(start)
            # `from . import paths` imports a module; `from .paths import REPO` a name in one.
            names.update(f"{start}.{a.name}" for a in node.names)
    return known_modules(names, known)


def project_files(project: Path) -> dict[str, Path]:
    """Each module of the project's `src` and `tests`, mapped to its file."""
    files: dict[str, Path] = {}
    for base in (project / "src", project / TESTS_DIR):
        for file in sorted(base.rglob("*.py")):
            if "__pycache__" in file.parts or ".venv" in file.parts:
                continue
            if name := module_name(file, project):
                files[name] = file
    return files


class ImportGraph(Mapping[str, set[str]]):
    """Each module of `files`, mapped to the modules that importing it imports directly. A
    module's file is parsed when it is first asked for, so a run of a few tests parses only
    what they reach."""

    def __init__(self, files: Mapping[str, Path]) -> None:
        self.files: Mapping[str, Path] = files
        self.parsed: dict[str, set[str]] = {}

    def __getitem__(self, name: str) -> set[str]:
        if name not in self.parsed:
            file = self.files[name]
            package = file.name == "__init__.py"
            self.parsed[name] = imported(file.read_text(), name, package, self.files)
        return self.parsed[name]

    def __iter__(self) -> Iterator[str]:
        return iter(self.files)

    def __len__(self) -> int:
        return len(self.files)


def import_graph(files: Mapping[str, Path]) -> ImportGraph:
    return ImportGraph(files)


def reached(graph: Mapping[str, set[str]], starts: Iterable[str]) -> set[str]:
    """The `starts` and every module they import, directly or through others."""
    seen: set[str] = set()
    todo = list(starts)
    while todo:
        name = todo.pop()
        if name not in seen:
            seen.add(name)
            todo.extend(graph.get(name, ()))
    return seen


def conftests(test_module: str, known: Container[str]) -> list[str]:
    """The `conftest` modules that apply to a test module: one in each package from `tests` down
    to the test's own."""
    parts = test_module.split(".")[:-1]
    return [
        name
        for n in range(1, len(parts) + 1)
        if (name := ".".join([*parts[:n], "conftest"])) in known
    ]


def test_inputs(
    test_file: str,
    project: Path,
    files: Mapping[str, Path],
    graph: Mapping[str, set[str]],
    root: Path,
    record: Mapping[str, Iterable[str]] | None = None,
) -> list[str]:
    """The paths, from `root`, that the tests in `test_file` (relative to `project`) read: the
    file, its fixtures, every module that loading either imports, and what `record` lists for any
    of those (the module's docstring says what it holds)."""
    module = module_name(project / test_file, project)
    if module is None:
        return [(project / test_file).relative_to(root).as_posix()]
    record = record or {}
    paths = {name: file.relative_to(root).as_posix() for name, file in files.items()}
    names = {path: name for name, path in paths.items()}
    modules: set[str] = set()
    todo = {module, *conftests(module, files)}
    while todo:
        found = reached(graph, todo) - modules
        modules |= found
        todo = {
            loaded
            for name in found
            if name in paths
            for loaded in recorded_modules(paths[name], record, names)
        }
        todo = known_modules(todo, files) - modules
    sources = {paths[name] for name in modules if name in paths}
    data = module_reads(record, sources, lambda path: (root / path).exists())
    if (project / test_file).relative_to(root).as_posix() == CARD_AUDIT:
        data.add(CARD_TREE)
    return sorted(sources | data)


def recorded_modules(
    path: str, record: Mapping[str, Iterable[str]], names: Mapping[str, str]
) -> set[str]:
    """The modules that `record` says the module file `path` loads. A package that lists its own
    folder imports each module it finds there, as `phase_draft.bridge` does. `names` gives each
    module file's module."""
    found: set[str] = set()
    folder = path.removesuffix("/__init__.py")
    for read in record.get(path, ()):
        if read in names:
            found.add(names[read])
        elif read == folder:
            found.update(n for p, n in names.items() if p.rpartition("/")[0] == folder)
    return found


# --- list ---


def collect(project: Project, root: Path) -> list[str]:
    """The node ids of every test of the project, as `tests/test_x.py::test`. A collection error
    raises, which leaves the family `incomplete`."""
    done = subprocess.run(
        [
            sys.executable,
            "-m",
            "pytest",
            "--collect-only",
            "-o",
            "addopts=",
            "-q",
            "-p",
            "no:cacheprovider",
        ],
        cwd=root / project.folder,
        capture_output=True,
        text=True,
    )
    if done.returncode not in (0, 5):  # 5: no tests collected
        raise RuntimeError(
            f"collecting {project.folder}'s tests failed:\n{done.stdout}{done.stderr}"
        )
    return [
        line
        for line in done.stdout.splitlines()
        if "::" in line and not line.startswith(" ")
    ]


def list_checks(family: str, root: Path, stage: str = "") -> list[dict[str, Any]]:
    """The family's checks with the inputs of their own."""
    history = None
    if family == "pytest" and stage == "gate":
        from . import stage_history

        history = stage_history.read()
    if (
        history
        and history.paths
        and not history.required
        and all(
            path.startswith((f"{CARD_TREE}/", "engine/crates/vellum_card/"))
            or path
            in {"data/card-text-allowlist.json", "data/oracle-exporter-gaps.json"}
            for path in history.paths
        )
    ):
        return []
    out: list[dict[str, Any]] = []
    for project in PROJECTS:
        folder = project.folder
        if family == "black":
            out.append(
                {
                    "check": f"black:{folder}",
                    "inputs": [f"{folder}/src", f"{folder}/{TESTS_DIR}"],
                }
            )
        elif family == "pyre":
            out.append(
                {
                    "check": f"pyre:{folder}",
                    "inputs": [
                        f"{folder}/src",
                        f"{folder}/{TESTS_DIR}",
                        f"{folder}/.pyre_configuration",
                    ],
                }
            )
        elif family == "pytest":
            path = root / folder
            files = project_files(path)
            graph = import_graph(files)
            record = load_record(root)
            cache: dict[str, list[str]] = {}
            for node in collect(project, root):
                test_file = node.split("::", 1)[0]
                if test_file not in cache:
                    cache[test_file] = test_inputs(
                        test_file, path, files, graph, root, record
                    )
                out.append(
                    {
                        "check": f"pytest:{folder}/{check_part(node)}",
                        "inputs": cache[test_file],
                    }
                )
            out.extend(
                {
                    "check": f"pytest:{folder}/{check_part(test_file)}::{READS_CHECK}",
                    "inputs": inputs,
                }
                for test_file, inputs in cache.items()
            )
        else:
            raise ValueError(f"unknown family {family!r}")
    if history is not None:
        out = [row for row in out if CARD_AUDIT not in row["inputs"]]
        # A gate without a change list leaves card readers to the candidate.
        if not history.supplied_paths:
            out = [
                row
                for row in out
                if not covers(row["inputs"], CARD_TREE)
                and not any(path.startswith(f"{CARD_TREE}/") for path in row["inputs"])
            ]
    return out


# --- run ---


def clip(text: str) -> str:
    text = " ".join(text.split())
    return text if len(text) <= MESSAGE_LIMIT else text[: MESSAGE_LIMIT - 1] + "…"


def tool(command: list[str], cwd: Path) -> tuple[int, str]:
    done = subprocess.run(command, cwd=cwd, capture_output=True, text=True)
    return done.returncode, done.stdout + done.stderr


def run_black(project: Project, root: Path) -> dict[str, Any] | None:
    code, output = tool(
        [sys.executable, "-m", "black", "--check", "--quiet", "."],
        root / project.folder,
    )
    # Black exits 1 when it would reformat a file and 123 when it failed on one.
    if code == 0:
        return {"outcome": "pass"}
    if code != 1:
        return None
    return {"outcome": "fail", "message": clip(output) or "would reformat files"}


PYRE_COMMAND = ["pyre", "--noninteractive", "--output=json", "check"]


def wsl_pyre(root: Path, cwd: Path) -> tuple[int, str, str]:
    """Run the locked Linux Pyre from the mounted lease, using a Linux virtualenv."""
    lock = hashlib.sha256((root / "tools" / "uv.lock").read_bytes()).hexdigest()
    # Keep the Linux environment off the Windows volume and independent of the
    # native project's .venv. Leases with the same lock use the same dependencies.
    script = f"""\
export PATH="$HOME/.local/bin:$PATH"
export UV_PROJECT_ENVIRONMENT="$HOME/.cache/vellum/pyre/{lock}"
uv sync --quiet --locked --project ../tools --no-install-project >&2 || exit 2
exec "$UV_PROJECT_ENVIRONMENT/bin/pyre" {' '.join(PYRE_COMMAND[1:])}
"""
    # Feed the script as bytes. wsl.exe receives no shell quoting or CRLF commands.
    done = subprocess.run(
        ["wsl.exe", "--cd", str(cwd), "--exec", "sh", "-s"],
        input=script.encode(),
        capture_output=True,
        cwd=cwd,
        env={**os.environ, "WSL_UTF8": "1"},
    )
    return (
        done.returncode,
        done.stdout.decode("utf-8", errors="replace"),
        done.stderr.decode("utf-8", errors="replace"),
    )


def run_pyre(project: Project, root: Path) -> dict[str, Any] | None:
    cwd = root / project.folder
    try:
        if sys.platform == "win32":
            code, output, log = wsl_pyre(root, cwd)
        else:
            done = subprocess.run(
                PYRE_COMMAND, cwd=cwd, capture_output=True, text=True, encoding="utf-8"
            )
            code, output, log = done.returncode, done.stdout, done.stderr
    except OSError as error:
        print(f"could not start Pyre in {cwd}: {error}", file=sys.stderr)
        return None
    try:
        errors = json.loads(output) if code in (0, 1) else None
    except ValueError:
        errors = None
    if code == 0 and errors == []:
        return {"outcome": "pass"}
    if code != 1 or not isinstance(errors, list) or not errors:
        print(
            f"Pyre did not check {cwd} (exit {code}):\n{log}{output}", file=sys.stderr
        )
        return None
    first = errors[0]
    for error in errors:
        print(f"{error['path']}:{error['line']}: {error['description']}")
    return {
        "outcome": "fail",
        "at": f"{project.folder}/{first['path']}:{first['line']}",
        "message": clip(first["description"]),
    }


def run_pytest(project: Project, nodes: list[str], root: Path, results: Path) -> None:
    """Runs the tests in `nodes` and appends their lines to `results`. A test file whose
    `pytest-reads` check is among them runs whole, since any of its tests may be the one that
    reads a file the record lacks."""
    whole = {n.split("::", 1)[0] for n in nodes if n.endswith(f"::{READS_CHECK}")}
    selected = [*sorted(whole), *(n for n in nodes if n.split("::", 1)[0] not in whole)]
    command = [sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider"]
    command += [
        "-p",
        "vellum_tools.ignite.python",
        "-p",
        "vellum_tools.ignite.pytest_reads",
    ]
    if len(nodes) >= PARALLEL_FROM:
        command += ["-n", str(WORKERS)]
    with tempfile.TemporaryDirectory(prefix="vellum-pytest-results-") as folder:
        seen = Path(folder) / "results.jsonl"
        subprocess.run(
            [*command, *selected],
            cwd=root / project.folder,
            env={
                **{k: v for k, v in os.environ.items() if k != RECORD_ENV},
                RESULTS_ENV: str(seen),
                PREFIX_ENV: f"{project.folder}/",
                ROOT_ENV: str(root),
            },
        )
        text = seen.read_text() if seen.exists() else ""
    append(results, judged(project, nodes, map(json.loads, text.splitlines()), root))


# A read the record lacks: the record's key, and the path missing from its entry.
Read = tuple[str, str]


def judged(
    project: Project, nodes: Iterable[str], lines: Iterable[dict[str, Any]], root: Path
) -> list[dict[str, Any]]:
    """The results of the checks `nodes`, from the lines the plugin below wrote for the tests
    that ran, each with the reads the record lacks under `reads`."""
    by_file: dict[str, list[dict[str, Any]]] = defaultdict(list)
    reads: dict[str, set[Read]] = defaultdict(set)
    for line in lines:
        node = line["check"].removeprefix(f"pytest:{project.folder}/")
        file = decode_part(node.split("::", 1)[0])
        reads[file].update((key, path) for key, path in line.pop("reads", ()))
        by_file[file].append(line)
    missing = missing_by_file(project, reads, root)
    unkeyed = bool(os.environ.get(UNKEYED_ENV))
    added = unkeyed and os.environ.get(CLASS_ENV) == "agent"
    if added and any(missing.values()):
        entries: dict[str, list[str]] = defaultdict(list)
        for key, path in sorted(set().union(*missing.values())):
            entries[key].append(path)
        add_to_record(root, [entries])
        print(f"added to {RECORD}, to be committed with your change:")
        print(json.dumps(entries, indent=2))
    wanted = {f"pytest:{project.folder}/{check_part(node)}" for node in nodes}
    out: list[dict[str, Any]] = []
    for file, tests in by_file.items():
        lacks = missing[file]
        for line in tests:
            if lacks and unkeyed:
                line["unkeyed"] = True
            elif lacks and line["outcome"] == "pass":
                line.update(outcome="fail", message=clip(message(lacks)))
        check = f"pytest:{project.folder}/{check_part(file)}::{READS_CHECK}"
        own: dict[str, Any] = {"check": check, "outcome": "pass"}
        if lacks and added:
            own.update(unkeyed=True, message=f"added to the record: {message(lacks)}")
        elif lacks:
            own.update(outcome="fail", message=message(lacks))
        out += [line for line in (*tests, own) if line["check"] in wanted]
    return out


def missing_by_file(
    project: Project, reads: Mapping[str, set[Read]], root: Path
) -> dict[str, set[Read]]:
    """The reads the record lacks for the tests of each test file in `reads`, which says which
    tests made them. Only the first test file of a process to load a module or fill a cache is seen
    to read what the others then use, so a read counts for each file that has the reading module
    among its inputs."""
    every: set[Read] = set().union(*reads.values())
    if not every:
        return {file: set() for file in reads}
    folder = root / project.folder
    files = project_files(folder)
    graph = import_graph(files)
    record = load_record(root)
    found: dict[str, set[Read]] = {}
    for file, own in reads.items():
        inputs = set(test_inputs(file, folder, files, graph, root, record))
        found[file] = {
            (key, path)
            for key, path in every
            if ((key, path) in own or key in inputs) and not covers(inputs, path)
        }
    return found


def message(missing: Iterable[Read]) -> str:
    """What to add to the record, as `<key> read <path>` pairs."""
    pairs = sorted(missing)
    listed = "; ".join(f"{key} read {path}" for key, path in pairs)
    files = " ".join(sorted({key for key, _ in pairs}))
    return (
        f"{RECORD} lacks: {listed}. Add each path to the entry of the file that read it, or run "
        f"`uv run --project tools python -m vellum_tools.ignite.python reads <test file>...` "
        f"({files}). Without the entry the tests' input hash would not change when the file does."
    )


def record_reads(root: Path, names: Sequence[str] = ()) -> int:
    """Runs the test files `names` (`tools/tests/test_x.py`), or every test of both projects, with
    the reads plugin recording, and adds what they read to the record. Returns the worst pytest
    exit code."""
    worst = 0
    for project in PROJECTS:
        folder = root / project.folder
        prefix = f"{project.folder}/"
        nodes = [n.removeprefix(prefix) for n in names if n.startswith(prefix)]
        if not folder.is_dir() or (names and not nodes):
            continue
        with tempfile.TemporaryDirectory(prefix="vellum-pytest-reads-") as seen:
            done = subprocess.run(
                [
                    sys.executable,
                    "-m",
                    "pytest",
                    "-q",
                    "-o",
                    "addopts=",
                    "-p",
                    "no:cacheprovider",
                    "-p",
                    "vellum_tools.ignite.pytest_reads",
                    "-n",
                    str(WORKERS),
                    *nodes,
                ],
                cwd=folder,
                env={**os.environ, RECORD_ENV: seen, ROOT_ENV: str(root)},
            )
            worst = max(worst, done.returncode)
            add_to_record(
                root, [json.loads(f.read_text()) for f in Path(seen).iterdir()]
            )
    return worst


def add_to_record(root: Path, seen: Iterable[Mapping[str, Iterable[str]]]) -> None:
    """Adds what each process of a recording run saw to the record. A test file's entry leaves
    out what is an input of its tests without one."""
    merged: dict[str, set[str]] = {k: set(v) for k, v in load_record(root).items()}
    for reads in seen:
        for key, paths in reads.items():
            merged.setdefault(key, set()).update(paths)
    for project in PROJECTS:
        folder = root / project.folder
        files = project_files(folder)
        graph = import_graph(files)
        tests = f"{project.folder}/{TESTS_DIR}/"
        for key in [k for k in merged if k.startswith(tests)]:
            others = {k: v for k, v in merged.items() if k != key}
            test_file = key.removeprefix(f"{project.folder}/")
            covered = set(test_inputs(test_file, folder, files, graph, root, others))
            merged[key] = {p for p in merged[key] if not covers(covered, p)}
    write_record(root, merged)


def covers(paths: Container[str], path: str) -> bool:
    """Whether `paths` holds `path` or a folder that holds it, whose tree ID covers it."""
    parts = path.split("/")
    return any("/".join(parts[:n]) in paths for n in range(1, len(parts) + 1))


def append(results: Path, lines: Iterable[dict[str, Any]]) -> None:
    with results.open("a") as out:
        for line in lines:
            out.write(json.dumps(line) + "\n")


def run_checks(family: str, names: Sequence[str], root: Path, results: Path) -> None:
    by_folder = {p.folder: p for p in PROJECTS}
    if family == "pytest":
        grouped: dict[str, list[str]] = {}
        for name in names:
            folder, _, node = name.removeprefix("pytest:").partition("/")
            grouped.setdefault(folder, []).append(decode_part(node))
        for folder, nodes in grouped.items():
            run_pytest(by_folder[folder], nodes, root, results)
        return
    runner = {"black": run_black, "pyre": run_pyre}[family]
    for name in names:
        folder = name.removeprefix(f"{family}:")
        result = runner(by_folder[folder], root)
        if result is not None:
            append(results, [{"check": name, **result}])


# --- the pytest plugin ---

# What each test (by node id) has done so far in this session: its outcome, its message and the
# reads that the record lacks, which the reads plugin puts on its teardown report.
_seen: dict[str, dict[str, Any]] = {}


def pytest_runtest_logreport(report: pytest.TestReport) -> None:
    """Folds the setup, call and teardown reports of a test into one result: a failure in any
    phase fails it, and a skip in setup or call is a pass that says it was skipped."""
    entry = _seen.setdefault(report.nodeid, {"outcome": "pass"})
    if reads := getattr(report, "unlisted_reads", None):
        entry["reads"] = reads
    if entry["outcome"] == "fail":
        return
    if report.failed:
        crash = getattr(report.longrepr, "reprcrash", None)
        entry["outcome"] = "fail"
        entry["message"] = clip(getattr(crash, "message", None) or str(report.longrepr))
        if crash is not None:
            entry["at"] = (
                f"{os.environ.get(PREFIX_ENV, '')}{_relative(crash.path)}:{crash.lineno}"
            )
    elif report.skipped and report.when in ("setup", "call"):
        reason = getattr(report, "wasxfail", None)
        if reason is None:
            longrepr = report.longrepr
            reason = longrepr[2] if isinstance(longrepr, tuple) else str(longrepr)
            entry["message"] = clip(f"skipped: {reason}")
        else:
            entry["message"] = clip(f"expected failure: {reason}")


def _relative(path: str) -> str:
    try:
        return Path(path).relative_to(Path.cwd()).as_posix()
    except ValueError:
        return path


def pytest_sessionfinish(session: pytest.Session) -> None:
    """Writes the results once, on the process that runs the session (not an xdist worker)."""
    results = os.environ.get(RESULTS_ENV)
    if not results or hasattr(session.config, "workerinput"):
        return
    prefix = os.environ.get(PREFIX_ENV, "")
    append(
        Path(results),
        (
            {"check": f"pytest:{prefix}{check_part(node)}", **entry}
            for node, entry in sorted(_seen.items())
        ),
    )


def main(argv: Sequence[str]) -> int:
    root = Path.cwd()
    if argv[:1] == ["reads"]:
        return record_reads(root, argv[1:])
    if len(argv) < 2 or argv[0] not in ("list", "run") or argv[1] not in FAMILIES:
        print(__doc__, file=sys.stderr)
        return 1
    verb, family, rest = argv[0], argv[1], list(argv[2:])
    if verb == "list":
        for line in list_checks(family, root, *rest):
            print(json.dumps(line))
        return 0
    results = os.environ.get(RESULTS_ENV)
    if not results:
        print(f"{RESULTS_ENV} is not set", file=sys.stderr)
        return 1
    run_checks(family, rest, root, Path(results))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
