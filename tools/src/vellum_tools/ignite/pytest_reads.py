"""What Python tests read and load at run time, recorded so that a pytest check's input hash
covers it.

A pytest check's inputs (`list_checks` in `vellum_tools.ignite.python`) are found statically: the
test's file, its conftest files and the modules that loading those imports. A test can also open a
data file while it runs, as `vellum_tools.client.motion_film` reads
`data/client/motion-recordings.json`, or call a function that imports a module only then. Nothing
in the source says which test does that, so before this record existed the check's input hash did
not change when the file did, and Ignite's gate reused a pass from before the change.

`data/pytest-reads.json` maps a repository-relative Python file to the tracked files, directories
and modules it reads or loads:

- The key of a read made while a module is being imported is that module. Whichever test imported
  it first, the entry is an input of every test that reaches the module.
- The key of any other read is the test file whose test (or its collection) was running. A
  function that caches what it read (`functools.cache`) would hide the read from the next test
  file in the same process, so the plugin clears the caches of both projects' modules whenever
  another test file starts.

This module is a pytest plugin, which the adapter loads for every pytest check
(`-p vellum_tools.ignite.pytest_reads`). It installs an audit hook (`sys.addaudithook`) that
watches every file opened for reading (the `open` event) and every directory listed
(`os.listdir`, `os.scandir`), and wraps `__import__` and `importlib.import_module`, which run for
an import inside a function even when the module is already loaded. A read or load that is not
among the test's inputs fails the test that made it, with a message naming the record's missing
entry; one during collection fails the tests of the file being collected, and one outside both
fails every test of the run. Python's import and installed-plugin discovery scans are part of
loading the Python environment.

With `IGNITE_RECORD_READS` set to a folder, each process writes what it saw there instead of
failing (`python -m vellum_tools.ignite.python reads` runs the tests that way and adds the result
to the record). Files read by a subprocess a test starts are not seen, since the hook lives in the pytest process
only: add those to the test file's entry by hand.
"""

from __future__ import annotations

import builtins
import functools
import importlib
import importlib.util
import json
import os
import subprocess
import sys
from collections.abc import Callable, Iterable, Mapping
from pathlib import Path
from types import FrameType
from typing import Any

import pytest

from vellum_tools.ignite.python import (
    RECORD,
    PROJECTS,
    RECORD_ENV,
    ROOT_ENV,
    ImportGraph,
    covers,
    import_graph,
    known_module,
    load_record,
    project_files,
    test_inputs,
)

# The two projects' folders, whose `src` and `tests` modules reads are attributed to.
PROJECT_FOLDERS = ("tools", "efficiency")
SOURCE_DIRS = ("src", "tests")
# Modules whose reads are Ignite's own bookkeeping, not a test's input.
OWN_MODULES = (
    "tools/src/vellum_tools/ignite/pytest_reads.py",
    "tools/src/vellum_tools/ignite/python.py",
)


def tracked(root: Path) -> tuple[frozenset[str], frozenset[str]]:
    """The files git tracks under `root`, and every directory that holds one."""
    done = subprocess.run(
        ["git", "ls-files", "-z"],
        cwd=root,
        capture_output=True,
        text=True,
        check=True,
    )
    files = frozenset(p for p in done.stdout.split("\0") if p)
    dirs: set[str] = set()
    for file in files:
        parts = file.split("/")[:-1]
        dirs.update("/".join(parts[:n]) for n in range(1, len(parts) + 1))
    return files, frozenset(dirs)


def repository_root() -> Path | None:
    """The checkout's root, or None when pytest runs outside a git checkout (as the adapter's
    own tests do), where there is nothing to watch."""
    if root := os.environ.get(ROOT_ENV):
        return Path(root).resolve()
    done = subprocess.run(
        ["git", "rev-parse", "--show-toplevel"],
        capture_output=True,
        text=True,
    )
    if done.returncode != 0:
        return None
    return Path(done.stdout.strip()).resolve()


class Watcher:
    """What the plugin has seen: every (key, path) read or loaded, and the ones the record lacks,
    by the test (node id), collected file or session that was running. `folder` is the project
    whose tests run."""

    def __init__(
        self, root: Path, record: Mapping[str, Iterable[str]], folder: str
    ) -> None:
        self.folder: str = folder
        self.project_files: dict[str, Path] = {}
        for project in PROJECTS:
            if (root / project.folder).is_dir():
                # Both projects have modules named `tests.*`; only this one's are loaded.
                found = project_files(root / project.folder)
                self.project_files = (
                    {**self.project_files, **found}
                    if project.folder == folder
                    else {**found, **self.project_files}
                )
        self.graph: ImportGraph = import_graph(self.project_files)
        # Each test file's inputs, and the test file whose caches are filled.
        self.inputs: dict[str, frozenset[str]] = {}
        self.current: str | None = None
        self.root: Path = root
        self.prefix: str = str(root) + os.sep
        self.record: dict[str, set[str]] = {
            module: set(paths) for module, paths in record.items()
        }
        files, dirs = tracked(root)
        self.files: frozenset[str] = files
        self.dirs: frozenset[str] = dirs
        self.sources: dict[str, str | None] = {}
        self.seen: dict[str, set[str]] = {}
        # The node id of the test running, or of the file being collected, or None.
        self.owner: str | None = None
        self.unlisted: dict[str | None, set[tuple[str, str]]] = {}
        self.busy = False

    def source(self, filename: str) -> str | None:
        """The repository path of a project module file, or None for any other file."""
        if filename in self.sources:
            return self.sources[filename]
        found: str | None = None
        if filename.startswith(self.prefix) and filename.endswith(".py"):
            rel = filename[len(self.prefix) :].replace(os.sep, "/")
            parts = rel.split("/")
            if (
                len(parts) > 2
                and parts[0] in PROJECT_FOLDERS
                and parts[1] in SOURCE_DIRS
                and rel not in OWN_MODULES
            ):
                found = rel
        self.sources[filename] = found
        return found

    def relative(self, path: object, directory: bool) -> str | None:
        """The repository path of a tracked file (or, for a listing, directory) that `path`
        names, or None."""
        if isinstance(path, os.PathLike):
            path = os.fspath(path)
        if isinstance(path, bytes):
            path = os.fsdecode(path)
        if not isinstance(path, str):
            return None
        full = os.path.realpath(os.path.abspath(path))
        if not full.startswith(self.prefix):
            return None
        rel = full[len(self.prefix) :].replace(os.sep, "/")
        if directory:
            return rel if rel in self.dirs else None
        if rel not in self.files:
            return None
        return rel

    def key(self, frame: FrameType | None) -> str | None:
        """The record's key for a read or import that `frame` makes: the project module being
        imported, if one is, else the test file that is running, else the innermost project
        module on the stack. None when no project code is on the stack."""
        innermost: str | None = None
        while frame is not None:
            if module := self.source(frame.f_code.co_filename):
                if frame.f_code.co_name == "<module>":
                    return module
                innermost = innermost or module
            frame = frame.f_back
        if innermost is None:
            return None
        return self.test_file() or innermost

    def test_file(self) -> str | None:
        """The repository path of the test file that is running or being collected."""
        if self.owner is None:
            return None
        return f"{self.folder}/{self.owner.split('::', 1)[0]}"

    def note(self, key: str, rel: str) -> None:
        self.seen.setdefault(key, set()).add(rel)
        if not self.listed(key, rel):
            self.unlisted.setdefault(self.owner, set()).add((key, rel))

    def loaded(self, names: Iterable[str], frame: FrameType) -> None:
        """Notes the project modules among `names`, which `frame` imported while running."""
        if self.busy:
            return
        self.busy = True
        try:
            key = self.key(frame)
            if key is None:
                return
            found = {known_module(name, self.project_files) for name in names}
            for name in found:
                # An entry for a module covers the packages that hold it.
                if name and not any(n.startswith(f"{name}.") for n in found):
                    self.note(key, self.path_of(name))
        finally:
            self.busy = False

    def path_of(self, module: str) -> str:
        return self.project_files[module].relative_to(self.root).as_posix()

    def start(self, owner: str) -> None:
        """Makes `owner` (a test's node id, or a file being collected) the one that reads belong
        to, and forgets what an earlier test file's tests cached."""
        self.owner = owner
        file = owner.split("::", 1)[0]
        if file != self.current:
            self.current = file
            clear_caches(self.source)

    def hook(self, event: str, args: tuple[Any, ...]) -> None:
        if self.busy or event not in ("open", "os.listdir", "os.scandir"):
            return
        self.busy = True
        try:
            if event == "open":
                if not reads(args):
                    return
                rel = self.relative(args[0], directory=False)
            else:
                rel = self.relative(args[0] if args[0] is not None else ".", True)
            if rel is None:
                return
            caller = sys._getframe(1)
            # The import system lists package directories and reads source files to import
            # them; the import graph covers what it finds.
            if caller.f_code.co_filename.startswith("<frozen importlib"):
                return
            # Finding installed plugins can list the working directory on sys.path.
            # A worker that already has the distribution lookup cached skips this scan.
            if (
                event == "os.listdir"
                and caller.f_globals.get("__name__") == "importlib.metadata"
                and caller.f_code.co_qualname == "FastPath.children"
            ):
                return
            key = self.key(caller)
            if key is not None:
                self.note(key, rel)
        finally:
            self.busy = False

    def listed(self, key: str, rel: str) -> bool:
        """Whether `rel` is an input of the tests that `key` (see `key`) stands for: listed in
        the record for a module, or among a test file's inputs, itself or a directory holding
        it, whose tree ID covers it."""
        if covers(self.record.get(key, set()), rel):
            return True
        if key != self.test_file():
            return False
        if key not in self.inputs:
            self.inputs[key] = frozenset(
                test_inputs(
                    key.removeprefix(f"{self.folder}/"),
                    self.root / self.folder,
                    self.project_files,
                    self.graph,
                    self.root,
                    self.record,
                )
            )
        return covers(self.inputs[key], rel)

    def missing_for(self, nodeid: str) -> set[tuple[str, str]]:
        """The unlisted reads that fail the test `nodeid`: its own, its file's collection's and
        the session's."""
        file = nodeid.split("::", 1)[0]
        return (
            self.unlisted.get(nodeid, set())
            | self.unlisted.get(file, set())
            | self.unlisted.get(None, set())
        )


def reads(args: tuple[Any, ...]) -> bool:
    """Whether an `open` audit event opens its file for reading. `open()` passes its mode
    string; `os.open` passes no mode and its flags."""
    mode = args[1] if len(args) > 1 else None
    if isinstance(mode, str):
        return "r" in mode or "+" in mode
    flags = args[2] if len(args) > 2 and isinstance(args[2], int) else 0
    return flags & (os.O_WRONLY | os.O_RDWR) != os.O_WRONLY


def clear_caches(source: Callable[[str], str | None]) -> None:
    """Empties every `functools` cache of the loaded modules that `source` knows."""
    for module in list(sys.modules.values()):
        file = getattr(module, "__file__", None)
        if not isinstance(file, str) or source(file) is None:
            continue
        for value in list(vars(module).values()):
            members = list(vars(value).values()) if isinstance(value, type) else []
            for held in (value, *members):
                held = getattr(held, "__func__", held)
                if isinstance(held, functools._lru_cache_wrapper):
                    held.cache_clear()


def watch_imports(watcher: Watcher) -> None:
    """Tells `watcher` of the imports that run inside a project's functions. The interpreter
    calls `builtins.__import__` for every `import` statement, whether or not the module is
    loaded already, so the first test to load a module does not hide it from the next.
    """
    plain_import: Callable[..., Any] = getattr(builtins, "__import__")
    plain_import_module: Callable[..., Any] = importlib.import_module

    def import_statement(
        name: str,
        globals: Mapping[str, object] | None = None,
        locals: Mapping[str, object] | None = None,
        fromlist: Iterable[str] | None = (),
        level: int = 0,
    ) -> Any:
        frame = sys._getframe(1)
        code = frame.f_code
        # The import graph covers what a module imports as it loads.
        if code.co_name != "<module>" and watcher.source(code.co_filename):
            package = str((globals or {}).get("__package__") or "")
            base = importlib.util.resolve_name("." * level + name, package)
            watcher.loaded([base, *(f"{base}.{n}" for n in fromlist or ())], frame)
        return plain_import(name, globals, locals, fromlist or (), level)

    def import_module(name: str, package: str | None = None) -> Any:
        frame = sys._getframe(1)
        if watcher.source(frame.f_code.co_filename):
            watcher.loaded([importlib.util.resolve_name(name, package)], frame)
        return plain_import_module(name, package)

    setattr(builtins, "__import__", import_statement)
    setattr(importlib, "import_module", import_module)


def message(missing: Iterable[tuple[str, str]]) -> str:
    pairs = sorted(missing)
    listed = "; ".join(f"{key} read {path}" for key, path in pairs)
    files = " ".join(sorted({key for key, _ in pairs}))
    return (
        f"read files that {RECORD} does not list ({listed}), so this check's input hash "
        f"would not change when they do. Add each path to the entry of the file that read it "
        f"there, or run `uv run --project tools python -m vellum_tools.ignite.python reads "
        f"<test file>...` ({files})."
    )


_watcher: Watcher | None = None


def pytest_configure(config: pytest.Config) -> None:
    global _watcher
    root = repository_root()
    if root is None:
        return
    folder = os.path.relpath(config.rootpath, root).split(os.sep)[0]
    watcher = Watcher(root, load_record(root), folder)
    sys.addaudithook(watcher.hook)
    watch_imports(watcher)
    _watcher = watcher


@pytest.hookimpl(wrapper=True)
def pytest_make_collect_report(collector: pytest.Collector) -> Any:
    watcher = _watcher
    if watcher is None or not isinstance(collector, pytest.Module):
        return (yield)
    before = watcher.owner
    watcher.start(collector.nodeid)
    try:
        return (yield)
    finally:
        watcher.owner = before


@pytest.hookimpl(wrapper=True)
def pytest_runtest_protocol(item: pytest.Item) -> Any:
    watcher = _watcher
    if watcher is None:
        return (yield)
    watcher.start(item.nodeid)
    try:
        return (yield)
    finally:
        watcher.owner = None


@pytest.hookimpl(wrapper=True)
def pytest_runtest_makereport(item: pytest.Item, call: pytest.CallInfo[None]) -> Any:
    """Fails a test's teardown report when it, its file's collection or the session read a file
    the record does not list (unless the run records reads instead)."""
    report = yield
    watcher = _watcher
    if (
        watcher is None
        or call.when != "teardown"
        or os.environ.get(RECORD_ENV)
        or report.failed
    ):
        return report
    missing = watcher.missing_for(item.nodeid)
    if missing:
        report.outcome = "failed"
        report.longrepr = message(missing)
    return report


def pytest_sessionfinish(session: pytest.Session) -> None:
    """With `IGNITE_RECORD_READS` set, writes what this process saw to a file of its own there."""
    watcher = _watcher
    folder = os.environ.get(RECORD_ENV)
    if watcher is None or not folder or not watcher.seen:
        return
    watcher.busy = True
    seen = {key: sorted(paths) for key, paths in watcher.seen.items()}
    (Path(folder) / f"{os.getpid()}.json").write_text(json.dumps(seen))
