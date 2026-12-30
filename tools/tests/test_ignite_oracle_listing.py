"""The `oracle` family's incremental listing (`vellum_tools.ignite.oracle_listing`): a fake
`vellum_scenario dump` writes the lines, and the tests count the scenarios each listing
exports. None of these tests needs the oracles."""

from __future__ import annotations

import hashlib
import json
import os
import sqlite3
import sys
import threading
from collections.abc import Callable, Iterator
from contextlib import nullcontext
from copy import deepcopy
from functools import partial
from pathlib import Path
from typing import Any

import pytest

from vellum_tools import card_store, oracle_exports, scenario_names
from vellum_tools.ignite import oracle as adapter

FIXTURE: Path = Path(__file__).parent / "fixtures" / "scenarios-xmage.json"
MODULE = "tools/src/vellum_tools/xmage_java.py"
# The real exporter, which `Fake` replaces with a counting one.
REAL_EXPORTED = adapter.exported

# Writes the lines of the file named by its first argument, filtered by `--names`, `--cards`,
# and `--generated 0`, and records its arguments beside that file.
FAKE_DUMP = """\
import json, sys
lines_file, args = sys.argv[1], sys.argv[2:]
with open(lines_file + ".args", "a") as log:
    log.write(json.dumps(args) + "\\n")
print("vellum_scenario: chose witnesses for 500 of 900 cards", file=sys.stderr)
print("a mutant panicked", file=sys.stderr)
names = None
if "--names" in args:
    names = set(open(args[args.index("--names") + 1]).read().splitlines())
cards = None
if "--cards" in args:
    cards = set(open(args[args.index("--cards") + 1]).read().splitlines())
generated = int(args[args.index("--generated") + 1]) if "--generated" in args else 0
def card_ok(card):
    if cards is None:
        return True
    return any(
        c == card or c.split(" // ")[0] == card or card.split(" // ")[0] == c
        for c in cards
    )
lines = open(lines_file, "rb").readlines()
if "--pages" in args:
    i = args.index("--pages")
    start, size = map(int, args[i+1:i+3])
    keys = sorted(set(json.loads(line)["card"] for line in lines))
    if start >= len(keys):
        sys.stdout.buffer.write(b"# 0 false\\n")
        sys.stdout.buffer.flush()
    else:
        offset = start
        while offset < len(keys):
            page = set(keys[offset:offset+size])
            more = offset + size < len(keys)
            rows = 0
            for line in lines:
                entry = json.loads(line)
                if entry["card"] not in page:
                    continue
                if entry["card"] == "Generated" and generated == 0:
                    continue
                if not card_ok(entry["card"]):
                    continue
                if names is None or f"{entry['card']} / {entry['name']}" in names:
                    sys.stdout.buffer.write(line)
                    rows += 1
            sys.stdout.buffer.write(f"# {rows} {str(more).lower()}\\n".encode())
            sys.stdout.buffer.flush()
            import os
            if os.environ.get("FAIL_PAGE") == str(offset):
                sys.exit(1)
            if not more:
                break
            offset += size
else:
    if "--page" in args:
        i = args.index("--page")
        start, size = map(int, args[i+1:i+3])
        keys = sorted(set(json.loads(line)["card"] for line in lines))
        page = set(keys[start:start+size])
        more = start + size < len(keys)
        lines = [line for line in lines if json.loads(line)["card"] in page]
    rows = 0
    for line in lines:
        entry = json.loads(line)
        if entry["card"] == "Generated" and generated == 0:
            continue
        if not card_ok(entry["card"]):
            continue
        if names is None or f"{entry['card']} / {entry['name']}" in names:
            sys.stdout.buffer.write(line)
            rows += 1
    if "--page" in args:
        sys.stdout.buffer.write(f"# {rows} {str(more).lower()}\\n".encode())
        import os
        if os.environ.get("FAIL_PAGE") == str(start):
            sys.exit(1)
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
            "data/oracle-unconfirmed.json": "[]",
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
        # The real dump embeds its scenarios in the executable.
        monkeypatch.setattr(adapter, "binary", lambda _repo: self.lines)
        monkeypatch.setattr(adapter.oracles, "root", lambda: tmp_path / "cache")
        monkeypatch.setattr(adapter.oracles, "require_built", lambda: None)
        monkeypatch.setattr(adapter, "exported", self.export)
        monkeypatch.setenv("IGNITE_CORES", "1")
        monkeypatch.delenv("IGNITE_CORES_FILE", raising=False)

    def write(self, entries: list[dict[str, object]]) -> None:
        self.lines.write_text("".join(json.dumps(e) + "\n" for e in entries))

    def export(
        self,
        entries: list[dict[str, object]],
        indices: list[int] | None = None,
        **_: object,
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


def test_a_listing_that_starts_during_another_of_the_same_cards_exports_nothing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """`ignite test` of a name that matches `oracle` and `oracle-nightly` checks lists both
    families at once. Each used to dump and export every card."""
    fake: Fake = Fake(tmp_path, monkeypatch, ENTRIES)
    # Set when the second listing waits, or exports for itself. The timeouts only catch a hang.
    second_acted: threading.Event = threading.Event()
    found: dict[str, list[dict[str, object]]] = {}

    def list_family(family: str) -> None:
        found[family] = adapter.list_checks(family, fake.repo)

    second: threading.Thread = threading.Thread(
        target=list_family, args=("oracle-nightly",)
    )

    def export(
        entries: list[dict[str, object]],
        indices: list[int] | None = None,
        **options: object,
    ) -> dict[str, str]:
        if threading.current_thread() is second:
            second_acted.set()
        else:
            second.start()
            assert second_acted.wait(30)
        return fake.export(entries, indices, **options)

    def said(*words: object, **_: object) -> None:
        if "waiting" in str(words[0]):
            second_acted.set()

    monkeypatch.setattr(adapter, "exported", export)
    monkeypatch.setattr(adapter.oracle_listing, "WAIT_NOTICE_S", 0.01)
    monkeypatch.setattr(adapter.oracle_listing, "print", said, raising=False)
    list_family("oracle")
    second.join(30)

    assert len(fake.exported) == len(ENTRIES)
    assert [line["digest"] for line in found["oracle-nightly"]] == [
        line["digest"] for line in found["oracle"]
    ]
    assert len(found["oracle"]) == len(ENTRIES) * len(adapter.ENGINES)


def test_a_listing_passes_on_the_progress_of_the_dump_and_nothing_else_it_says(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    Fake(tmp_path, monkeypatch, ENTRIES).listed()
    said = capsys.readouterr().err
    assert "vellum_scenario: chose witnesses for 500 of 900 cards\n" in said
    assert "panicked" not in said


def write_store(repo: Path, cards: dict[str, str], melds: str = "") -> None:
    """A card store of `cards`, each with its Oracle text, the card `melds` names melding
    into "Brisela"."""
    card_store.write(
        repo / "data" / "card-store.tsv",
        [
            card_store.line(
                "card",
                name,
                {
                    "name": name,
                    "scryfall_id": name,
                    "faces": [{"name": name, "oracle_text": text}],
                    **({"meld": {"into": "Brisela"}} if name == melds else {}),
                },
            )
            for name, text in cards.items()
        ],
    )


def test_a_card_store_change_reexports_only_the_scenarios_naming_the_card(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    def scenario(card: str, *hand: str) -> dict[str, object]:
        players = [{"hand": [card, *hand]}]
        return {"card": card, "name": "casts", "setup": {"players": players}}

    pool = [scenario("Bruna"), scenario("Opt"), scenario("Shock", "Opt")]
    fake = Fake(tmp_path, monkeypatch, pool)
    cards = {"Brisela": "Flying", "Bruna": "Vigilance", "Opt": "Scry 1.", "Shock": "2."}
    write_store(fake.repo, cards, "Bruna")
    assert len(fake.listed()) == 3

    # Another card joins the store: nothing names it, so nothing exports.
    cards["Unrelated"] = "Draw a card."
    write_store(fake.repo, cards, "Bruna")
    assert fake.listed() == []

    # The other card of an interaction changes, and then a meld partner.
    cards["Opt"] = "Scry 2."
    write_store(fake.repo, cards, "Bruna")
    assert fake.listed() == ["Opt / casts", "Shock / casts"]
    cards["Brisela"] = "Flying, first strike"
    write_store(fake.repo, cards, "Bruna")
    assert fake.listed() == ["Bruna / casts"]

    # A clean listing gives the same checks and digests.
    incremental = fake.found
    monkeypatch.setattr(adapter.oracle_listing, "path", lambda: tmp_path / "clean")
    assert len(fake.listed()) == 3
    assert fake.found == incremental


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


def test_an_edit_to_an_exporter_declared_by_pattern_reexports_everything(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = Fake(tmp_path, monkeypatch, ENTRIES)
    pattern = MODULE.removesuffix(".py") + "*.py"
    (fake.repo / "ignite/checks/oracle.toml").write_text(
        f'[family.oracle]\ndigest_inputs = ["{pattern}"]\n'
    )
    fake.listed()
    (fake.repo / MODULE).write_text("# an exporter, edited\n")
    assert len(fake.listed()) == len(ENTRIES)


def test_a_harness_edit_neither_dumps_nor_exports_again(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = Fake(tmp_path, monkeypatch, ENTRIES)
    fake.listed()
    before = fake.found
    dumps: Path = Path(f"{fake.lines}.args")
    dumps.unlink()
    harness = fake.repo / adapter.ENGINE_SIDES["forge"][0]
    harness.parent.mkdir(parents=True)
    harness.write_text("// edited\n")
    assert fake.listed() == []
    assert not dumps.exists()
    edited = fake.found
    assert [a["check"] for a, b in zip(edited, before) if a != b] == [
        a["check"] for a in before if str(a["check"]).endswith("/forge")
    ]
    monkeypatch.setattr(
        adapter.oracle_listing, "path", lambda: tmp_path / "fresh.sqlite"
    )
    assert len(fake.listed()) == len(ENTRIES)
    assert fake.found == edited


def test_run_dumps_only_the_scenarios_its_checks_name(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = Fake(tmp_path, monkeypatch, ENTRIES)
    entries = adapter.selected(
        ["oracle:Trinket+Mage/finds+an+artifact/forge"], fake.repo
    ).entries
    assert entries == ENTRIES[2:]
    args = json.loads(Path(f"{fake.lines}.args").read_text())
    assert "--cards" in args


def test_selected_keeps_mixed_labels_in_dump_order(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    pool: list[dict[str, object]] = [
        {"card": "Generated", "name": "Generated 2"},
        {"card": "Mana", "name": "counters a spell"},
    ]
    pool.extend(ENTRIES)
    fake = Fake(tmp_path, monkeypatch, pool)
    selection = adapter.selected(
        [
            adapter.check_name("oracle", ENTRIES[0], "forge"),
            "oracle:Mana+Tithe/missing/xmage",
            adapter.check_name("oracle", pool[0], "xmage"),
            adapter.check_name("oracle", ENTRIES[0], "xmage"),
        ],
        fake.repo,
    )
    assert selection.entries == [pool[0], ENTRIES[0]]
    assert selection.indices == [1, 1]
    assert selection.wanted == {
        "Generated / Generated 2": {"xmage"},
        "Mana Tithe / counters a spell": {"forge", "xmage"},
        "Mana Tithe / missing": {"xmage"},
    }


def test_dump_intersects_exact_labels_with_card_and_face_names(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    pool: list[dict[str, object]] = [
        dict[str, object](card=card, name="cast")
        for card in ["Front", "Front // Back", "Front // Other", "Frontier", "Other"]
    ]
    fake: Fake = Fake(tmp_path, monkeypatch, pool)
    full = list(adapter.dump_lines(fake.repo, 0))

    def scoped(names: list[str] | None, cards: list[str] | None) -> list[bytes]:
        return list(adapter.dump_lines(fake.repo, 0, names=names, cards=cards))

    assert scoped([], None) == []
    assert scoped(None, []) == []
    assert scoped(None, ["Front"]) == full[:3]
    assert scoped(None, ["Front // Back"]) == full[:2]
    labels = ["Front // Other / cast", "Front / cast", "Other / cast"]
    assert scoped(labels, ["Front // Back", "Frontier"]) == full[:1]


def export_in_worker(
    checkout: Path,
    cards: set[str],
    parent_pid: int,
    entries: list[dict[str, object]],
    indices: list[int],
    **_: object,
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


def test_tip_listing_shares_card_reads_without_sharing_answers(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    entries = json.loads(FIXTURE.read_text())
    paying = next(
        e for e in entries if e["name"] == "Mana Tithe: the controller pays {1}"
    )
    entries.append(dict(entries[0], card="Generated", name="Generated 1"))
    entries.sort(key=lambda e: (e["card"], e["name"]))
    fake: Fake = Fake(tmp_path, monkeypatch, entries)
    monkeypatch.setattr(adapter, "exported", REAL_EXPORTED)
    monkeypatch.setattr(
        adapter, "xmage_cards", lambda: set(scenario_names.named_cards(entries))
    )
    monkeypatch.setattr(adapter.oracles, "checkout", lambda _: tmp_path)
    monkeypatch.setattr(adapter.oracle_listing, "BATCH", 1)
    monkeypatch.setattr(adapter.oracle_listing, "PAGE_CARDS", 2)
    island = "engine/cards/island.rs"
    monkeypatch.setattr(adapter, "card_paths", lambda _: {"Island": island})

    read_values: Callable[[card_store.Store, str], tuple[bytes, ...]] = (
        card_store.Store._read_values
    )
    reads: list[str] = []

    def lookup(store: card_store.Store, name: str) -> tuple[bytes, ...]:
        reads.append(name)
        return read_values(store, name)

    keys: Callable[[oracle_exports.Exports], dict[str, str]] = (
        oracle_exports.Exports.keys
    )
    prepared: list[oracle_exports.Exports] = []

    def capture(exports: oracle_exports.Exports) -> dict[str, str]:
        prepared.append(exports)
        return keys(exports)

    def listing() -> list[dict[str, object]]:
        return adapter.list_checks("oracle-nightly", fake.repo, "nightly")

    monkeypatch.setattr(card_store.Store, "_read_values", lookup)
    monkeypatch.setattr(oracle_exports.Exports, "keys", capture)
    with monkeypatch.context() as uncached:
        uncached.setattr(card_store, "cached_reads", nullcontext)
        uncached.setattr(
            adapter.oracle_listing, "path", lambda: tmp_path / "cold.sqlite"
        )
        expected = listing()
    before, expected_exports = reads[:], prepared[:]
    reads.clear()
    prepared.clear()

    actual = listing()
    assert actual == expected
    assert prepared == expected_exports
    assert len(actual) == len(entries) * len(adapter.ENGINES)
    assert [row["inputs"] for row in actual if "inputs" in row] == [[island], [island]]
    assert before.count("card:Island") > reads.count("card:Island") == 1
    assert len(reads) < len(before)

    changed_entries = deepcopy(entries)
    changed = changed_entries[entries.index(paying)]
    answer = next(a for a in changed["actions"] if a.get("kind") == "YesNo")
    answer["pick"] = {"pick": "No"}
    fake.write(changed_entries)
    prepared.clear()
    updated = listing()
    assert [row["check"] for row in updated] == [row["check"] for row in actual]
    assert [
        adapter.parse_name(str(new["check"]))
        for old, new in zip(actual, updated, strict=True)
        if old != new
    ] == [("Mana Tithe", paying["name"], engine) for engine in adapter.ENGINES]
    assert len(prepared) == 1
    assert "setChoice(playerA, false);" in prepared[0].xmage[0].body
    assert len(prepared[0].forge) == 1


def test_an_export_uses_the_cores_its_grant_gains(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A listing that starts on one core exports in this process, and in worker processes once
    Ignite raises the number in its cores file."""
    listing = adapter.oracle_listing
    grant: Path = tmp_path / "cores"
    grant.write_text("1", encoding="utf-8")
    monkeypatch.setenv("IGNITE_CORES_FILE", str(grant))
    monkeypatch.setattr(listing, "BATCH", 1)
    monkeypatch.setattr(listing, "MAX_WORKERS", 2)

    def dumped() -> Iterator[Any]:
        for i in range(5):
            if i == 2:
                grant.write_text("2", encoding="utf-8")
            entry: dict[str, object] = {"card": "Opt", "name": str(i)}
            yield adapter.oracle_listing.Listed(entry, f"hash {i}", i, pending=entry)

    with listing.Cache.open(tmp_path / "exports.sqlite", "key") as cache:
        listing.finish(dumped(), cache, exporting_process)
        found = cache.get([f"hash {i}" for i in range(5)])
    here = str(os.getpid())
    assert found["hash 0"] == here
    assert here not in {found[f"hash {i}"] for i in (2, 3, 4)}


def exporting_process(
    entries: list[dict[str, object]], _indices: list[int]
) -> dict[str, str]:
    return {oracle_exports.label(entry): str(os.getpid()) for entry in entries}


def _full_gate_lines(
    fake: Fake,
    monkeypatch: pytest.MonkeyPatch,
    files: dict[str, str],
) -> list[dict[str, object]]:
    """Reference gate output computed by filtering the full dump without card bounds."""
    monkeypatch.setattr(adapter, "gate_cards", lambda *_: None)
    return adapter.list_checks("oracle", fake.repo, "gate")


def test_gate_listing_bounds_dump_and_matches_full_filtering(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    pool: list[dict[str, object]] = [
        {
            "card": "Generated",
            "name": "Generated 1",
            "setup": {"hand": ["Trinket Mage"]},
        },
        {"card": "Generated", "name": "Generated 2", "setup": {"hand": ["Mana Tithe"]}},
        {"card": "Mana Tithe", "name": "counters a spell", "setup": {"seed": 0}},
        {"card": "Mana Tithe", "name": "is paid for", "setup": {"seed": 1}},
        {"card": "Trinket Mage", "name": "finds an artifact", "setup": {"seed": 0}},
        {"card": "Trinket Mage", "name": "finds nothing", "setup": {"seed": 1}},
        {"card": "Unrelated", "name": "never dumped", "setup": {"seed": 0}},
    ]
    fake = Fake(tmp_path, monkeypatch, pool)
    edited_path = "engine/cards/c/abc/trinket_mage.rs"
    files = {
        "Mana Tithe": "engine/cards/c/abc/mana_tithe.rs",
        "Trinket Mage": edited_path,
        "Unrelated": "engine/cards/c/abc/unrelated.rs",
    }
    monkeypatch.setattr(adapter, "card_paths", lambda _: files)
    args_log = Path(f"{fake.lines}.args")

    # Warm the cache with a full legacy listing first.
    fake.listed()
    args_log.unlink()

    history = tmp_path / "history.json"
    monkeypatch.setenv("IGNITE_STAGE_HISTORY", str(history))
    req_witness = adapter.check_name("oracle", pool[3], "forge")
    req_missing = "oracle:Missing+Card/missing+scenario/xmage"
    history.write_text(
        json.dumps(
            {
                "changed_paths": [edited_path, "engine/cards/c/abc/deleted.rs"],
                "required": [req_witness, req_missing, "rust:unrelated"],
            }
        )
    )

    # Bounded gate listing hits the warm cache (0 re-exports) and skips Generated + Unrelated.
    fake.exported = []
    bounded = adapter.list_checks("oracle", fake.repo, "gate")
    assert fake.exported == []
    dump_args = json.loads(args_log.read_text().splitlines()[-1])
    assert "--cards" in dump_args
    assert dump_args[dump_args.index("--generated") + 1] == "0"

    # Exact ordered names, inputs, and digests match full filtering.
    with monkeypatch.context() as ctx:
        full = _full_gate_lines(fake, ctx, files)
    assert bounded == full
    assert [line["check"] for line in bounded] == [
        adapter.check_name("oracle", pool[3], "xmage"),
        adapter.check_name("oracle", pool[3], "forge"),
        adapter.check_name("oracle", pool[4], "xmage"),
        adapter.check_name("oracle", pool[4], "forge"),
        adapter.check_name("oracle", pool[5], "xmage"),
        adapter.check_name("oracle", pool[5], "forge"),
    ]

    # Witness change outside the edited card re-exports only that witness with its global index.
    changed_pool = list(pool)
    changed_pool[3] = {**pool[3], "setup": {"seed": 99}}
    fake.write(changed_pool)
    fake.exported = []
    after_witness = adapter.list_checks("oracle", fake.repo, "gate")
    assert fake.exported == ["Mana Tithe / is paid for"]
    with monkeypatch.context() as ctx:
        full_after = _full_gate_lines(fake, ctx, files)
    assert after_witness == full_after
    assert after_witness[0]["digest"] != bounded[0]["digest"]
    assert after_witness[2:] == bounded[2:]

    # A required Generated scenario requests generated seeds and preserves drawn inputs.
    req_gen = adapter.check_name("oracle", changed_pool[1], "xmage")
    history.write_text(
        json.dumps({"changed_paths": [edited_path], "required": [req_gen]})
    )
    args_log.unlink()
    gen_bounded = adapter.list_checks("oracle", fake.repo, "gate")
    gen_args = json.loads(args_log.read_text().splitlines()[-1])
    assert "--cards" in gen_args
    assert gen_args[gen_args.index("--generated") + 1] == str(adapter.oracles.GENERATED)
    with monkeypatch.context() as ctx:
        gen_full = _full_gate_lines(fake, ctx, files)
    assert gen_bounded == gen_full
    assert gen_bounded[0]["inputs"] == [files["Mana Tithe"]]

    # Ambiguous required check falls back to a full dump.
    history.write_text(
        json.dumps({"changed_paths": [edited_path], "required": ["oracle:malformed"]})
    )
    args_log.unlink()
    # A new build: the full listings above saved the whole dump of the last one.
    extra: dict[str, object] = {"card": "Unrelated", "name": "also never dumped"}
    fake.write([*changed_pool, extra])
    fallback = adapter.list_checks("oracle", fake.repo, "gate")
    fb_args = json.loads(args_log.read_text().splitlines()[-1])
    assert "--cards" not in fb_args
    assert fb_args[fb_args.index("--generated") + 1] == str(adapter.oracles.GENERATED)
    assert len(fallback) == 4

    # Empty gate does not invoke vellum_scenario dump at all.
    args_log.unlink()
    monkeypatch.setenv("IGNITE_GATE_PATHS", "[]")
    history.write_text(json.dumps({"changed_paths": [edited_path], "required": []}))
    assert adapter.list_checks("oracle", fake.repo, "gate") == []
    assert not args_log.exists()


def test_selected_skips_generated_seeds_when_not_needed(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = Fake(tmp_path, monkeypatch, ENTRIES)
    args_log = Path(f"{fake.lines}.args")
    assert not adapter.selected([], fake.repo).entries
    assert not args_log.exists()

    entries = adapter.selected(
        ["oracle:Trinket+Mage/finds+an+artifact/forge"], fake.repo
    ).entries
    assert entries == ENTRIES[2:]
    args = json.loads(args_log.read_text().splitlines()[-1])
    assert "--cards" in args
    assert args[args.index("--generated") + 1] == "0"


def test_nightly_retry_skips_completed_cards_and_preserves_the_whole_listing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    pool: list[dict[str, object]] = [
        {"card": "Front", "name": "cast"},
        {"card": "Front // Back", "name": "cast"},
    ]
    for i in sorted(range(1, 101), key=str):
        pool.append(
            {
                "card": "Generated",
                "name": f"Generated {i}",
                "setup": {"hand": ["Front"]},
            }
        )
    pool.extend(ENTRIES)
    pool.append({**ENTRIES[-1], "setup": {"seed": 2}})
    fake: Fake = Fake(tmp_path, monkeypatch, pool)
    monkeypatch.setattr(adapter.oracle_listing, "PAGE_CARDS", 2)
    monkeypatch.setattr(adapter.oracle_listing, "BATCH", 8)
    files: dict[str, str] = {"Front": "engine/cards/front.rs"}
    monkeypatch.setattr(adapter, "card_paths", lambda _: files)

    def listing() -> list[dict[str, object]]:
        return adapter.list_checks("oracle-nightly", fake.repo, "nightly")

    def pages() -> list[int]:
        args = Path(str(fake.lines) + ".args")
        calls = [json.loads(line) for line in args.read_text().splitlines()]
        args.unlink()
        assert all(call[call.index("--generated") + 1] == "100" for call in calls)
        return [
            int(call[call.index("--pages" if "--pages" in call else "--page") + 1])
            for call in calls
        ]

    # A failure after a valid trailer still leaves that page unfinished, and a cold
    # run starts only one dump process for pages 0, 2 and 4.
    monkeypatch.setenv("FAIL_PAGE", "4")
    with pytest.raises(RuntimeError, match="failed"):
        listing()
    assert pages() == [0]
    assert len(fake.exported) == 104
    # Each finished page prints a line, so a long listing is not killed as silent.
    printed = capsys.readouterr().err
    assert [f"cards from {start}," in printed for start in (0, 2, 4)] == [
        True,
        True,
        False,
    ]
    monkeypatch.delenv("FAIL_PAGE")
    fake.exported.clear()
    resumed = listing()
    assert pages() == [4]
    assert fake.exported == ["Trinket Mage / finds an artifact"] * 2
    assert len(resumed) == len(pool) * 2
    assert listing() == resumed
    assert not Path(str(fake.lines) + ".args").exists()
    files["Front"] = "engine/cards/moved.rs"
    assert listing()[4]["inputs"] == [files["Front"]]
    files["Front"] = "engine/cards/front.rs"

    # A rebuild changes the same binary path. Only the changed line needs export,
    # and all uncached pages stream from one process.
    fake.write([{**pool[0], "changed": True}, *pool[1:]])
    fake.exported.clear()
    assert listing() != resumed
    assert pages() == [0]
    assert fake.exported == ["Front / cast"]
    (fake.repo / MODULE).write_text("# exporter changed")
    fake.exported.clear()
    listing()
    assert pages() == [0]
    assert len(fake.exported) == len(pool)

    fake.write(pool)
    monkeypatch.setattr(
        adapter.oracle_listing, "path", lambda: tmp_path / "fresh.sqlite"
    )
    assert adapter.list_checks("oracle-nightly", fake.repo, "legacy") == resumed
    assert pages() == [0]


def test_repeated_labels_do_not_poison_the_first_lines_export(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = Fake(tmp_path, monkeypatch, [ENTRIES[0], {**ENTRIES[0], "value": 2}])
    fake.listed()
    fake.write(ENTRIES[:1])
    assert not fake.listed()
    cached = fake.found
    monkeypatch.setattr(
        adapter.oracle_listing, "path", lambda: tmp_path / "fresh.sqlite"
    )
    fake.listed()
    assert fake.found == cached


def test_nightly_seed_count_and_page_size_invalidate_saved_pages(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    pool: list[dict[str, object]] = [{"card": "Generated", "name": "Generated 1"}]
    pool.extend(ENTRIES)
    fake: Fake = Fake(tmp_path, monkeypatch, pool)
    monkeypatch.setattr(adapter, "card_paths", lambda _: {})
    log: Path = Path(str(fake.lines) + ".args")

    def listing() -> list[dict[str, object]]:
        log.unlink(missing_ok=True)
        return adapter.list_checks("oracle-nightly", fake.repo, "nightly")

    full = listing()
    monkeypatch.setattr(adapter.oracles, "GENERATED", 0)
    assert listing() == full[2:]
    monkeypatch.setattr(adapter.oracle_listing, "PAGE_CARDS", 1)
    assert listing() == full[2:]
    assert len(log.read_text().splitlines()) == 1
    # One page fits. Adding a new build must evict the older pages even if
    # the new listing fails before it can prune the export cache.
    with sqlite3.connect(adapter.oracle_listing.path()) as db:
        limit = db.execute("SELECT MAX(length(payload)) FROM pages").fetchone()[0]
        monkeypatch.setattr(adapter.oracle_listing, "PAGE_BYTES", limit)
        fake.write(ENTRIES)
        monkeypatch.setenv("FAIL_PAGE", "1")
        with pytest.raises(RuntimeError, match="failed"):
            listing()
        size = db.execute("SELECT SUM(length(payload)) FROM pages").fetchone()[0]
        assert 0 < size <= limit


def test_nightly_streaming_skips_cached_middle_page_and_matches_single_page(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    pool: list[dict[str, object]] = [
        dict[str, object](card=f"Card {i}", name="cast") for i in range(6)
    ]
    fake: Fake = Fake(tmp_path, monkeypatch, pool)
    monkeypatch.setattr(adapter.oracle_listing, "PAGE_CARDS", 2)
    monkeypatch.setattr(adapter, "card_paths", lambda _: {})
    log: Path = Path(str(fake.lines) + ".args")

    # Warm the cache with single-page mode as reference output.
    single_db = tmp_path / "single.sqlite"
    monkeypatch.setattr(adapter.oracle_listing, "path", lambda: single_db)
    key = adapter.oracle_listing.exporter_key(
        fake.repo, [o.commit for o in adapter.oracles.ORACLES]
    )
    page_k = adapter.oracle_listing.page_key(
        adapter.binary(fake.repo), adapter.oracles.GENERATED, key, fake.repo
    )
    with adapter.oracle_listing.Cache.open(single_db, key) as cache:
        expected = adapter.oracle_listing.nightly(
            page_k,
            lambda start: adapter.dump_lines(
                fake.repo, adapter.oracles.GENERATED, page=start
            ),
            cache,
            adapter.kept,
            adapter.exported,
        )
    assert len(log.read_text().splitlines()) == 3
    log.unlink()

    # Streaming mode yields the identical listing in 1 process.
    stream_db = tmp_path / "stream.sqlite"
    monkeypatch.setattr(adapter.oracle_listing, "path", lambda: stream_db)
    with adapter.oracle_listing.Cache.open(stream_db, key) as cache:
        streamed = adapter.oracle_listing.nightly(
            page_k,
            lambda start: adapter.dump_lines(
                fake.repo, adapter.oracles.GENERATED, page=start
            ),
            cache,
            adapter.kept,
            adapter.exported,
            dump_pages=lambda start: adapter.dump_lines(
                fake.repo, adapter.oracles.GENERATED, page=start, pages=True
            ),
        )
    assert streamed == expected
    assert len(log.read_text().splitlines()) == 1
    log.unlink()

    # Drop pages 0 and 4 while keeping page 2 cached: streams [0] (stops before 2) and [4].
    with sqlite3.connect(stream_db) as db:
        db.execute("DELETE FROM pages WHERE start IN (0, 4)")
        db.commit()
    with adapter.oracle_listing.Cache.open(stream_db, key) as cache:
        resumed = adapter.oracle_listing.nightly(
            page_k,
            lambda start: adapter.dump_lines(
                fake.repo, adapter.oracles.GENERATED, page=start
            ),
            cache,
            adapter.kept,
            adapter.exported,
            dump_pages=lambda start: adapter.dump_lines(
                fake.repo, adapter.oracles.GENERATED, page=start, pages=True
            ),
        )
    assert resumed == expected
    calls = [json.loads(line) for line in log.read_text().splitlines()]
    assert [int(c[c.index("--pages") + 1]) for c in calls] == [0, 4]


def test_a_listing_of_named_groups_dumps_and_exports_only_their_cards(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    named = Fake(tmp_path / "named", monkeypatch, ENTRIES)
    part = adapter.list_checks("oracle", named.repo, "author", ["Trinket+Mage"])
    assert named.exported == ["Trinket Mage / finds an artifact"]
    dumps = Path(f"{named.lines}.args").read_text().splitlines()
    assert len(dumps) == 1 and "--cards" in json.loads(dumps[0])

    whole = Fake(tmp_path / "whole", monkeypatch, ENTRIES)
    full = adapter.list_checks("oracle", whole.repo, "author")
    assert len(whole.exported) == len(ENTRIES)
    assert part == [line for line in full if "Trinket+Mage" in str(line["check"])]


def test_a_second_scoped_listing_of_the_same_build_dumps_and_exports_nothing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake: Fake = Fake(tmp_path, monkeypatch, ENTRIES)
    dumps: Path = Path(f"{fake.lines}.args")

    def listing() -> tuple[list[dict[str, object]], int, list[str]]:
        """A listing's lines, and the dumps and exports it ran."""
        dumps.unlink(missing_ok=True)
        fake.exported = []
        found = adapter.list_checks("oracle", fake.repo, "author", ["Mana+Tithe"])
        ran = len(dumps.read_text().splitlines()) if dumps.exists() else 0
        return found, ran, fake.exported

    first, ran, exported = listing()
    assert (ran, len(exported)) == (1, 2)
    assert listing() == (first, 0, [])

    changed = [{**ENTRIES[0], "setup": {"seed": 9}}, *ENTRIES[1:]]
    fake.write(changed)
    second, ran, exported = listing()
    assert (ran, exported) == (1, ["Mana Tithe / counters a spell"])
    assert second[0]["digest"] != first[0]["digest"]
    assert second[2:] == first[2:]

    # Other cards of the same build are another dump.
    dumps.unlink()
    adapter.list_checks("oracle", fake.repo, "author", ["Trinket+Mage"])
    assert len(dumps.read_text().splitlines()) == 1


def test_overlapping_requests_generate_each_card_once_through_edits_and_removals(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    opt: dict[str, object] = {"card": "Opt", "name": "scries", "setup": {"seed": 0}}
    pool: list[dict[str, object]] = [ENTRIES[0], ENTRIES[1], opt, ENTRIES[2]]
    fake: Fake = Fake(tmp_path, monkeypatch, pool)
    generated: list[list[str]] = []

    real: Callable[..., Iterator[bytes]] = adapter.dump_lines

    def logged(repo: Path, count: int, *args: Any) -> Iterator[bytes]:
        cards = args[-1]
        generated.append(list(cards))
        return real(repo, count, *args)

    monkeypatch.setattr(adapter, "dump_lines", logged)

    def listing(*groups: str) -> list[dict[str, object]]:
        generated.clear()
        fake.exported = []
        return adapter.list_checks("oracle", fake.repo, "author", groups)

    def clean(*groups: str) -> list[dict[str, object]]:
        with monkeypatch.context() as patch:
            path = tmp_path / f"clean-{len(list(tmp_path.glob('clean-*')))}" / "db"
            patch.setattr(adapter.oracle_listing, "path", lambda: path)
            return listing(*groups)

    listing("Mana+Tithe", "Opt")
    assert generated == [["Mana Tithe", "Opt"]]
    overlapping = listing("Opt", "Trinket+Mage")
    assert generated == [["Trinket Mage"]]
    assert fake.exported == ["Trinket Mage / finds an artifact"]
    assert overlapping == clean("Opt", "Trinket+Mage")

    # A run of named checks reads what the listings saved.
    generated.clear()
    names = [str(line["check"]) for line in overlapping]
    entries = adapter.selected(names, fake.repo).entries
    assert entries == [opt, ENTRIES[2]]
    assert generated == []

    # An edit is a new build: it dumps again and exports only the changed line.
    edited = {**opt, "setup": {"seed": 5}}
    fake.write([ENTRIES[0], ENTRIES[1], edited, ENTRIES[2]])
    second = listing("Opt", "Trinket+Mage")
    assert fake.exported == ["Opt / scries"]
    assert second == clean("Opt", "Trinket+Mage")

    # So is a removal, whose checks leave the list.
    fake.write([ENTRIES[0], ENTRIES[1], ENTRIES[2]])
    third = listing("Opt", "Trinket+Mage")
    assert fake.exported == []
    assert third == clean("Opt", "Trinket+Mage")
    assert [line["check"] for line in third] == [
        adapter.check_name("oracle", ENTRIES[2], engine) for engine in adapter.ENGINES
    ]


def test_a_dump_that_fails_is_not_saved(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fake = Fake(tmp_path, monkeypatch, ENTRIES)
    command = adapter.dump_command(fake.repo)
    failing = [sys.executable, "-c", "raise SystemExit(1)"]
    monkeypatch.setattr(adapter, "dump_command", lambda _repo: failing)
    with pytest.raises(RuntimeError):
        adapter.list_checks("oracle", fake.repo, "author", ["Mana+Tithe"])
    monkeypatch.setattr(adapter, "dump_command", lambda _repo: command)
    assert len(adapter.list_checks("oracle", fake.repo, "author", ["Mana+Tithe"])) == 4


def test_the_groups_name_each_card_and_each_front_face_as_checks_do(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    cards = {"Fire // Ice": "a.rs", "Trinket Mage": "b.rs"}
    monkeypatch.setattr(adapter, "card_paths", lambda _: cards)
    assert adapter.group_names(tmp_path) == {
        "groups": ["Fire", "Fire+%2F%2F+Ice", "Generated", "Trinket+Mage"],
        "reserved": [],
    }


def test_a_played_batch_reads_each_card_record_once(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    entries: list[dict[str, object]] = json.loads(FIXTURE.read_text())
    entries.append(dict(entries[0], name="one Vellum fails", failure="boom"))
    fake: Fake = Fake(tmp_path, monkeypatch, entries)
    cards: set[str] = set(scenario_names.named_cards(entries))
    card_store.write(
        fake.repo / "data" / "card-store.tsv",
        [
            card_store.line(
                "card",
                name,
                {
                    "name": name,
                    "scryfall_id": name,
                    "faces": [{"name": name, "type_line": "Creature"}],
                },
            )
            for name in cards
        ],
    )
    monkeypatch.setattr(card_store, "STORE", fake.repo / "data" / "card-store.tsv")
    monkeypatch.setattr(adapter.oracles, "checkout", lambda _: tmp_path)
    read_values: Callable[[card_store.Store, str], tuple[bytes, ...]] = (
        card_store.Store._read_values
    )
    reads: list[str] = []

    def lookup(store: card_store.Store, name: str) -> tuple[bytes, ...]:
        reads.append(name)
        return read_values(store, name)

    monkeypatch.setattr(card_store.Store, "_read_values", lookup)

    def prepare(exporter: str) -> tuple[oracle_exports.Exports, list[str]]:
        reads.clear()
        exports = adapter.oracle_prepared.prepare(
            fake.repo, entries, entries, cards=lambda: cards, exporter=exporter
        )
        return exports, list(reads)

    # A cache that holds nothing shows what the batch reads without sharing.
    with monkeypatch.context() as patch:
        patch.setattr(card_store, "READ_CACHE_SIZE", 0)
        expected, unshared = prepare("unshared")
    exports, shared = prepare("shared")
    assert sorted(shared) == sorted(set(unshared))
    assert len(shared) < len(unshared)
    assert exports == expected
    assert [e["name"] for e in exports.skipped].count("one Vellum fails") == 1
