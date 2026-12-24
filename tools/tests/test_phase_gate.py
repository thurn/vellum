"""The landing gate runs the translator's tests for every change to the translator."""

from __future__ import annotations

import tomllib
from fnmatch import fnmatch

from vellum_tools.ignite import python as adapter
from vellum_tools.paths import REPO

MANIFEST = "ignite/checks/python.toml"
TRANSLATOR = ("vellum_tools.phase_draft", "vellum_tools.draft")


def test_a_translator_change_runs_every_translator_test_in_the_gate() -> None:
    """`gate_inputs` in ignite/checks/python.toml names the translator's tests by the start of
    their file names, and its modules by pattern. A module or a test file that it misses would
    leave those tests to the gate's budget, which passes over a test with no record."""
    manifest = tomllib.loads((REPO / MANIFEST).read_text())
    named = manifest["family"]["pytest"]["gate_inputs"]
    files = adapter.project_files(REPO / "tools")
    graph = adapter.import_graph(files)
    paths = {name: file.relative_to(REPO).as_posix() for name, file in files.items()}
    translator = [path for name, path in paths.items() if name.startswith(TRANSLATOR)]
    tests = [
        path
        for name, path in paths.items()
        if name.startswith("tests.test_")
        and any(module.startswith(TRANSLATOR[0]) for module in graph[name])
    ]
    assert translator and tests
    for test in tests:
        check = f"pytest:{test}::"
        patterns = [
            pattern
            for prefix, listed in named.items()
            if check.startswith(prefix)
            for pattern in listed
        ]
        missed = [
            path
            for path in [*translator, "data/phase-data.json"]
            if not any(fnmatch(path, pattern) for pattern in patterns)
        ]
        assert not missed, (
            f"{test} tests the translator, but no key of `gate_inputs` in {MANIFEST} runs it "
            f"for a change to {missed[0]}: name it test_phase*.py, or add its pattern there"
        )
