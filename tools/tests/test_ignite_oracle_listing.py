"""The `oracle` family's incremental listing (`vellum_tools.ignite.oracle_listing`): a fake
`vellum_scenario dump` writes the lines, and the tests count the scenarios each listing
exports. None of these tests needs the oracles."""

from __future__ import annotations

import hashlib
import json
import os
import sqlite3
import sys
from functools import partial
from pathlib import Path

import pytest

from vellum_tools import oracle_exports
from vellum_tools.ignite import oracle as adapter

FIXTURE: Path = Path(__file__).parent / "fixtures" / "scenarios-xmage.json"
MODULE = "tools/src/vellum_tools/xmage_java.py"
# The real exporter, which `Fake` replaces with a counting one.
REAL_EXPORTED = adapter.exported

# Writes the lines of the file named by its first argument, or only those whose label the file
# after `--names` gives, and records its arguments beside that file.
FAKE_DUMP = """\
import json, sys
lines_file, args = sys.argv[1], sys.argv[2:]
with open(lines_file + ".args", "a") as log:
    log.write(json.dumps(args) + "\\n")
names = None
if "--names" in args:
    names = set(open(args[args.index("--names") + 1]).read().splitlines())
for line in open(lines_file, "rb"):
    entry = json.loads(line)
    if names is None or f"{entry['card']} / {entry['name']}" in names:
        sys.stdout.buffer.write(line)
"""

ENTRIES: list[dict[str, object]] = [
    {"card": "Mana Tithe", "name": "counters a spell", "setup": {"seed": 0}},
    {"card": "Mana Tithe", "name": "is paid for", "setup": {"seed": 1}},
    {"card": "Trinket Mage", "name": "finds an artifact", "setup": {"seed": 0}},
]


class Fake:
    """A repository, a dump binary writing `entries` and an exporter that counts what it
    exports. A digest hashes the scenario and its index, as the real one does."""

    def __init__(
        self,
        tmp_path: Path,
        monkeypatch: pytest.MonkeyPatch,
        entries: list[dict[str, object]],
    ) -> None:
        self.repo: Path = tmp_path / "repo"
        self.found: list[dict[str, object]] = []
        for name, text in {
            "data/oracle-divergences.json": "[]",
            "data/oracle-exporter-gaps.json": "[]",
            "ignite/checks/oracle.toml": f'[family.oracle]\ndigest_inputs = ["{MODULE}"]\n',
            MODULE: "# an exporter\n",
        }.items():
            (self.repo / name).parent.mkdir(parents=True, exist_ok=True)
            (self.repo / name).write_text(text)
        self.lines: Path = tmp_path / "dump.jsonl"
        self.write(entries)
        script = tmp_path / "fake_dump.py"
        script.write_text(FAKE_DUMP)
        self.exported: list[str] = []
        command = [sys.executable, str(script), str(self.lines)]
        monkeypatch.setattr(adapter, "dump_command", lambda _repo: command)
        monkeypatch.setattr(adapter.oracles, "root", lambda: tmp_path / "cache")
        monkeypatch.setattr(adapter.oracles, "require_built", lambda: None)
        monkeypatch.setattr(adapter, "exported", self.export)
        monkeypatch.setenv("IGNITE_CORES", "1")
        monkeypatch.delenv("IGNITE_CORES_FILE", raising=False)

    def write(self, entries: list[dict[str, object]]) -> None:
        self.lines.write_text("".join(json.dumps(e) + "\n" for e in entries))

    def export(
        self, entries: list[dict[str, object]], indices: list[int] | None = None
    ) -> dict[str, str]:
        assert indices is not None
        found = {}
        for entry, index in zip(entries, indices):
            label = oracle_exports.label(entry)
            self.exported.append(label)
            text = json.dumps([entry, index], sort_keys=True)
            found[label] = hashlib.sha256(text.encode()).hexdigest()
        return found

    def listed(self) -> list[str]:
        """The labels a listing exports, the listing's lines left in `self.found`."""
        self.exported = []
        self.found = adapter.list_checks("oracle", self.repo)
        return self.exported


def test_a_second_listing_of_an_unchanged_dump_exports_nothing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = Fake(tmp_path, monkeypatch, ENTRIES)
    assert len(fake.listed()) == len(ENTRIES)
    first = fake.found
    assert fake.listed() == []
    assert fake.found == first
    assert len(first) == len(ENTRIES) * len(adapter.ENGINES)


def test_a_changed_line_reexports_only_its_scenario(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = Fake(tmp_path, monkeypatch, ENTRIES)
    fake.listed()
    before = {line["check"]: line["digest"] for line in fake.found}
    fake.write([ENTRIES[0], {**ENTRIES[1], "setup": {"seed": 2}}, ENTRIES[2]])
    assert fake.listed() == ["Mana Tithe / is paid for"]
    after = {line["check"]: line["digest"] for line in fake.found}
    changed = sorted(str(c) for c in before if before[c] != after[c])
    assert changed == [
        "oracle:Mana+Tithe/is+paid+for/forge",
        "oracle:Mana+Tithe/is+paid+for/xmage",
    ]


def test_an_exporter_edit_reexports_everything(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = Fake(tmp_path, monkeypatch, ENTRIES)
    fake.listed()
    (fake.repo / MODULE).write_text("# an exporter, edited\n")
    assert len(fake.listed()) == len(ENTRIES)
    assert fake.listed() == []


def test_run_dumps_only_the_scenarios_its_checks_name(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = Fake(tmp_path, monkeypatch, ENTRIES)
    entries, _ = adapter.selected(
        "oracle", ["oracle:Trinket+Mage/finds+an+artifact/forge"], fake.repo
    )
    assert entries == ENTRIES[2:]
    args = json.loads(Path(f"{fake.lines}.args").read_text())
    assert "--names" in args


def export_in_worker(
    checkout: Path,
    cards: set[str],
    parent_pid: int,
    entries: list[dict[str, object]],
    indices: list[int],
) -> dict[str, str]:
    assert os.getpid() != parent_pid
    return oracle_exports.Exports.prepare(entries, checkout, indices, cards).keys()


def test_parallel_batches_preserve_listing_digests_and_cache_rows(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Serial and parallel batches keep each scenario's place in the whole dump."""
    entries = sorted(
        json.loads(FIXTURE.read_text()), key=lambda e: (e["card"], e["name"])
    )
    fake = Fake(tmp_path, monkeypatch, entries)
    monkeypatch.setattr(adapter, "exported", REAL_EXPORTED)
    cards = {str(e["card"]) for e in entries}
    monkeypatch.setattr(adapter, "xmage_cards", lambda: cards)
    monkeypatch.setattr(adapter.oracles, "checkout", lambda _oracle: tmp_path)
    whole = oracle_exports.Exports.prepare(entries, tmp_path, cards=cards).keys()
    expected = adapter.lines("oracle", entries, whole, fake.repo)
    monkeypatch.setattr(adapter.oracle_listing, "BATCH", 1)
    serial = adapter.oracle_listing.path()
    assert adapter.list_checks("oracle", fake.repo) == expected

    parallel = tmp_path / "parallel.sqlite"
    monkeypatch.setattr(adapter.oracle_listing, "path", lambda: parallel)
    monkeypatch.setattr(
        adapter, "exported", partial(export_in_worker, tmp_path, cards, os.getpid())
    )
    grant = tmp_path / "cores"
    grant.write_text("2", encoding="utf-8")
    monkeypatch.setenv("IGNITE_CORES_FILE", str(grant))
    assert adapter.list_checks("oracle", fake.repo) == expected

    def rows(path: Path) -> list[tuple[str, str, str]]:
        with sqlite3.connect(path) as db:
            return db.execute(
                "SELECT entry_hash, exporter_key, export FROM exports ORDER BY entry_hash"
            ).fetchall()

    assert rows(parallel) == rows(serial)
