"""The pytest reads plugin: a test that reads a data file the record does not list is judged on its
own assertions, but its result may not be saved, and its file's `pytest-reads` check fails with the
entry to add. Once the record lists the file, it is among the test's inputs, so editing it changes
the test's input hash and editing an unrelated file does not."""

from __future__ import annotations

import hashlib
import json
import os
import subprocess
from pathlib import Path

import pytest

from vellum_tools.ignite import pytest_reads
from vellum_tools.ignite import python as adapter

READER = """\
import json
from functools import cache
from pathlib import Path

TABLE = Path(__file__).resolve().parents[3] / "data" / "table.json"


@cache
def table() -> dict[str, int]:
    return json.loads(TABLE.read_text())
"""

TESTS = """\
from pkg import reader


def test_reads_the_table() -> None:
    assert reader.table()["a"] == 1


def test_also_reads_the_table() -> None:
    assert reader.table()["b"] == 2
"""

FAILING = """\
def test_fails() -> None:
    assert 1 == 2
"""

OUTER = """\
from .test_middle import VALUE


def test_value() -> None:
    assert VALUE == 1
"""

PLUGIN_TESTS = """\
import os

import mdformat
import pytest

# A spelling pytest's own plugin discovery has not already cached.
SEARCH_PATH = "./."


def test_discovers_formatter_plugin(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.syspath_prepend(SEARCH_PATH)
    assert mdformat.text("~~strike~~", extensions={"gfm"}).strip() == "~~strike~~"


def test_lists_project_directory() -> None:
    assert "pyproject.toml" in os.listdir(SEARCH_PATH)
"""

NODE = "tests/test_reader.py::test_reads_the_table"
READS = "tests/test_reader.py::pytest-reads"
PROJECT = adapter.Project("tools", "pkg")


@pytest.fixture(autouse=True)
def gate(monkeypatch: pytest.MonkeyPatch) -> None:
    """The variables of a landing's gate under a daemon that knows unkeyed results."""
    monkeypatch.setenv(adapter.UNKEYED_ENV, "1")
    monkeypatch.setenv(adapter.CLASS_ENV, "land")


def write(root: Path, files: dict[str, str]) -> None:
    for name, text in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)


def checkout(root: Path) -> None:
    """A git checkout with a `tools` project whose `pkg.reader` reads `data/table.json`, an
    unrelated `data/other.json` and an empty record."""
    write(
        root,
        {
            "tools/pyproject.toml": '[tool.pytest.ini_options]\npythonpath = ["src"]\n',
            "tools/src/pkg/__init__.py": "",
            "tools/src/pkg/reader.py": READER,
            "tools/tests/__init__.py": "",
            "tools/tests/test_reader.py": TESTS,
            "data/table.json": '{"a": 1, "b": 2}\n',
            "data/other.json": "{}\n",
            adapter.RECORD: '{"reads": {}}\n',
        },
    )
    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
    subprocess.run(["git", "add", "-A"], cwd=root, check=True)


def run(root: Path, nodes: list[str]) -> dict[str, dict[str, str]]:
    results = root.parent / f"{root.name}-results.jsonl"
    results.unlink(missing_ok=True)
    adapter.run_pytest(PROJECT, nodes, root, results)
    return {r["check"]: r for r in map(json.loads, results.read_text().splitlines())}


def input_hash(root: Path) -> str:
    project = root / "tools"
    files = adapter.project_files(project)
    graph = adapter.import_graph(files)
    record = adapter.load_record(root)
    paths = adapter.test_inputs(
        "tests/test_reader.py", project, files, graph, root, record
    )
    return hashlib.sha256(
        b"".join(p.encode() + (root / p).read_bytes() for p in paths)
    ).hexdigest()


def test_a_read_the_record_lacks_is_not_saved_until_recorded_and_then_is_an_input(
    tmp_path: Path,
) -> None:
    root = tmp_path / "repo"
    checkout(root)
    write(root, {"tools/tests/test_reader.py": f"{TESTS}\n\n{FAILING}"})
    check = f"pytest:tools/{NODE}"
    reads = f"pytest:tools/{READS}"
    nodes = [NODE, "tests/test_reader.py::test_fails", READS]

    results = run(root, nodes)
    assert set(results) == {f"pytest:tools/{node}" for node in nodes}
    assert results[check] == {"check": check, "outcome": "pass", "unkeyed": True}
    broken = results["pytest:tools/tests/test_reader.py::test_fails"]
    assert broken["outcome"] == "fail" and "assert 1 == 2" in broken["message"]
    failed = results[reads]
    assert failed["outcome"] == "fail"
    assert "tools/tests/test_reader.py read data/table.json" in failed["message"]
    # Nothing edits the tree of a gate, and the check says the same when it is run again alone.
    assert adapter.load_record(root) == {}
    assert run(root, [READS]) == {reads: failed}
    assert "data/table.json" not in adapter.test_inputs(
        "tests/test_reader.py",
        root / "tools",
        adapter.project_files(root / "tools"),
        adapter.import_graph(adapter.project_files(root / "tools")),
        root,
        adapter.load_record(root),
    )

    # Recording runs every test once; the read belongs to the test file, so the cache that
    # keeps its second test from opening the file again does not matter.
    adapter.record_reads(root)
    assert adapter.load_record(root) == {
        "tools/tests/test_reader.py": ["data/table.json"]
    }
    results = run(root, [NODE, READS])
    assert results[check] == {"check": check, "outcome": "pass"}
    assert results[reads] == {"check": reads, "outcome": "pass"}

    recorded = input_hash(root)
    (root / "data/other.json").write_text('{"x": 1}\n')
    assert input_hash(root) == recorded
    (root / "data/table.json").write_text('{"a": 1, "b": 3}\n')
    assert input_hash(root) != recorded


def test_a_run_in_an_agents_tree_adds_the_entry_itself(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = tmp_path / "repo"
    checkout(root)
    monkeypatch.setenv(adapter.CLASS_ENV, "agent")
    results = run(root, [NODE, READS])
    assert results[f"pytest:tools/{READS}"]["outcome"] == "pass"
    # The hashes were taken before the entry was there.
    assert all(result["unkeyed"] for result in results.values())
    assert adapter.load_record(root) == {
        "tools/tests/test_reader.py": ["data/table.json"]
    }
    assert "unkeyed" not in run(root, [NODE])[f"pytest:tools/{NODE}"]


def test_a_daemon_that_would_save_the_pass_is_told_of_a_failure(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = tmp_path / "repo"
    checkout(root)
    monkeypatch.delenv(adapter.UNKEYED_ENV)
    monkeypatch.setenv(adapter.CLASS_ENV, "agent")
    cached = "tests/test_reader.py::test_also_reads_the_table"
    results = run(root, [NODE, cached])
    # The second test finds the table cached, and its input hash lacks the file all the same.
    for node in (NODE, cached):
        failed = results[f"pytest:tools/{node}"]
        assert failed["outcome"] == "fail"
        assert "test_reader.py read data/table.json" in failed["message"]
    assert adapter.load_record(root) == {}


def test_a_test_module_that_another_one_imports_is_not_an_unlisted_read(
    tmp_path: Path,
) -> None:
    """pytest reads a test module's source itself to rewrite its asserts. The import graph has
    the module already, whichever module imports it."""
    root = tmp_path / "repo"
    checkout(root)
    write(
        root,
        {
            "tools/tests/test_inner.py": "VALUE = 1\n",
            "tools/tests/test_middle.py": "from .test_inner import VALUE\n",
            "tools/tests/test_outer.py": OUTER,
        },
    )
    subprocess.run(["git", "add", "-A"], cwd=root, check=True)
    nodes = [f"tests/test_outer.py::{name}" for name in ("test_value", "pytest-reads")]
    for _ in range(2):  # Without a compiled copy of the modules, and with one.
        results = run(root, nodes)
        assert [r["outcome"] for r in results.values()] == ["pass", "pass"]
        assert not any("unkeyed" in r for r in results.values())


LAZY = """\
def load() -> int:
    from . import inner

    return inner.VALUE
"""

LAZY_TEST = """\
from pkg import lazy


def test_loads_a_module_while_it_runs() -> None:
    assert lazy.load() == 1
"""


def test_a_later_test_file_is_held_to_what_an_earlier_one_loaded_or_cached(
    tmp_path: Path,
) -> None:
    """One process runs many test files. The first to import a module inside a function leaves it
    loaded, and the first to call a cached reader leaves its result, so without care only the
    first file would be told that its inputs lack them."""
    root = tmp_path / "repo"
    checkout(root)
    write(
        root,
        {
            "tools/src/pkg/lazy.py": LAZY,
            "tools/src/pkg/inner.py": "VALUE = 1\n",
            "tools/tests/test_lazy.py": LAZY_TEST,
            "tools/tests/test_lazy_too.py": LAZY_TEST,
            "tools/tests/test_reader_too.py": TESTS,
        },
    )
    files = ["test_lazy", "test_lazy_too", "test_reader", "test_reader_too"]
    lazy_node = "test_loads_a_module_while_it_runs"
    nodes = [f"tests/{f}.py::{lazy_node}" for f in files[:2]]
    nodes += [f"tests/{f}.py::test_reads_the_table" for f in files[2:]]
    checks = [f"pytest:tools/tests/{f}.py::pytest-reads" for f in files]
    every = nodes + [check.removeprefix("pytest:tools/") for check in checks]
    missing = {
        "test_lazy": "tools/src/pkg/inner.py",
        "test_lazy_too": "tools/src/pkg/inner.py",
        "test_reader": "data/table.json",
        "test_reader_too": "data/table.json",
    }
    results = run(root, every)
    for file, node, check in zip(files, nodes, checks):
        assert results[f"pytest:tools/{node}"]["unkeyed"]
        failed = results[check]
        assert failed["outcome"] == "fail"
        assert f"{file}.py read {missing[file]}" in failed["message"]

    # Recording one test file adds its entry alone, and the module it loads is then an input.
    adapter.record_reads(root, ["tools/tests/test_lazy.py"])
    record = adapter.load_record(root)
    assert record == {"tools/tests/test_lazy.py": ["tools/src/pkg/inner.py"]}
    results = run(root, every)
    outcomes = [results[check]["outcome"] for check in checks]
    assert outcomes == ["pass", "fail", "fail", "fail"]


def test_what_a_module_reads_as_it_loads_belongs_to_the_module(tmp_path: Path) -> None:
    root = tmp_path / "repo"
    checkout(root)
    write(
        root,
        {
            "tools/src/pkg/reader.py": f"{READER}\n\ntable()\n",
            "tools/tests/test_too.py": "from pkg import reader\n\n\ndef test_x() -> None: ...\n",
        },
    )
    # One process loads the module once, and its read counts for both test files.
    checks = [READS, "tests/test_too.py::pytest-reads"]
    for failed in run(root, checks).values():
        assert "tools/src/pkg/reader.py read data/table.json" in failed["message"]
    adapter.record_reads(root)
    # Any test that imports the module reads the file, whichever test loaded it here.
    assert adapter.load_record(root)["tools/src/pkg/reader.py"] == ["data/table.json"]
    write(root, {"tools/tests/test_other.py": "from pkg import reader\n"})
    project = root / "tools"
    files = adapter.project_files(project)
    assert "data/table.json" in adapter.test_inputs(
        "tests/test_other.py",
        project,
        files,
        adapter.import_graph(files),
        root,
        adapter.load_record(root),
    )


def test_plugin_discovery_does_not_hide_a_real_directory_read(tmp_path: Path) -> None:
    root = tmp_path / "repo"
    checkout(root)
    write(root, {"tools/tests/test_reader.py": PLUGIN_TESTS})
    discovery = "tests/test_reader.py::test_discovers_formatter_plugin"
    listing = "tests/test_reader.py::test_lists_project_directory"
    discovered = run(root, [discovery])[f"pytest:tools/{discovery}"]
    assert discovered["outcome"] == "pass", discovered
    assert "unkeyed" not in discovered
    results = run(root, [discovery, listing, READS])
    assert results[f"pytest:tools/{listing}"]["unkeyed"]
    failed = results[f"pytest:tools/{READS}"]
    assert failed["outcome"] == "fail"
    assert "tools/tests/test_reader.py read tools." in failed["message"]


def test_a_recorded_file_that_was_deleted_is_not_an_input(tmp_path: Path) -> None:
    root = tmp_path / "repo"
    checkout(root)
    adapter.write_record(
        root, {"tools/src/pkg/reader.py": ["data/table.json", "data/gone.json"]}
    )
    found = adapter.module_reads(
        adapter.load_record(root),
        ["tools/src/pkg/reader.py"],
        lambda path: (root / path).exists(),
    )
    assert found == {"data/table.json"}


def test_only_opening_a_file_for_reading_counts_as_a_read() -> None:
    assert pytest_reads.reads(("f", "r", 0))
    assert pytest_reads.reads(("f", "rb", 0))
    assert pytest_reads.reads(("f", "w+", 0))
    assert not pytest_reads.reads(("f", "w", 0))
    assert not pytest_reads.reads(("f", "ab", 0))
    assert pytest_reads.reads(("f", None, os.O_RDONLY))
    assert pytest_reads.reads(("f", None, os.O_RDWR | os.O_CREAT))
    assert not pytest_reads.reads(("f", None, os.O_WRONLY | os.O_CREAT))


def test_the_record_gives_no_adapter_the_cards() -> None:
    """An adapter module's entry is an input of every test that reaches the module, so card
    files listed there would rerun those tests on every card landing."""
    record = adapter.load_record(Path(__file__).resolve().parents[2])
    cards = {
        key: path
        for key, paths in record.items()
        if key.startswith("tools/src/")
        for path in paths
        if path == "engine" or path.startswith("engine/cards")
    }
    assert cards == {}
