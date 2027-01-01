"""`just sprint record`: the rows it writes from a packet of `just set check` and from the
paired games, what it refuses, and how the rows are read back."""

from __future__ import annotations

import json
import os
from collections.abc import Sequence
from pathlib import Path
from typing import Any

import pytest

from vellum_tools import card_store, set_groups
from vellum_tools.sprint import outcomes, plan

NAMES = ("Alpha", "Beta", "Gamma")
EPIC = "## common. Day 3\n\n## cards-2. Batch 2, Standard, 2 cards\n\n- Alpha\n- Beta\n\n## reading. Other\n\n- not a card\n"


def record(name: str) -> card_store.Json:
    face = {"name": name, "type_line": "Creature", "oracle_text": ""}
    return {
        "name": name,
        "first_set": "lea",
        "layout": "normal",
        "keywords": ["Flying"],
        "faces": [face],
    }


def tickets(*args: str) -> Any:
    """The sprint's epic and the epic of day 3, as `ignite ticket` prints them."""
    if args[0] == "show":
        return {"design": EPIC}
    if "--label" in args:
        return [{"id": "SPRNT", "type": "epic", "title": plan.EPIC}]
    title = f"{plan.EPIC}, day 3: Made up"
    return [{"id": "SPRNT.3", "title": title, "status": "open"}]


def pair(name: str, **changes: object) -> card_store.Json:
    found = {"card": name, "pairs": 4, "no_stack": 0, "failed": 0, "differs": []}
    return {**found, **changes}


def card_file(root: Path, name: str) -> Path:
    return set_groups.SetGroups().card_path(record(name), root / "cards")


def sources(
    root: Path, packet: card_store.Json | None, *found: card_store.Json
) -> outcomes.Sources:
    store = root / "cards.jsonl"
    card_store.write(
        store, [card_store.line("card", name, record(name)) for name in NAMES]
    )
    for name in NAMES:
        path = card_file(root, name)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("")
        os.utime(path, ns=(0, 0))
    written = root / "packet.json"
    written.unlink(missing_ok=True)
    if packet is not None:
        written.write_text(json.dumps(packet))

    def pairs(names: Sequence[str]) -> list[card_store.Json]:
        return [p for p in found if p["card"] in names]

    return outcomes.Sources(root, root / "cards", store, written, pairs, tickets)


def checked(*names: str, **changes: object) -> card_store.Json:
    """The packet of a run in which these cards passed everything, but for `changes`."""
    packet: card_store.Json = {
        "cards": {name: {"failures": []} for name in names},
        "debts": {},
        "unproven": {},
        "gaps": {},
        "played": list(names),
        "confirmed": {name: True for name in names},
        "unrecorded": {name: 0 for name in names},
    }
    return {**packet, **changes}


def test_a_batch_with_a_debt_needs_a_ticket(tmp_path: Path) -> None:
    packet = checked(
        "Alpha",
        "Beta",
        unproven={"Alpha": ["a", "b"]},
        confirmed={"Alpha": True, "Beta": False},
        debts={"Beta": ["ui"]},
    )
    made = sources(tmp_path, packet, pair("Alpha"), pair("Beta", differs=["life"]))
    with pytest.raises(ValueError) as refused:
        outcomes.record([], 3, 2, sources=made)
    message = str(refused.value)
    assert "Alpha: scenarios misses 2" in message
    assert "Beta: oracle none, pairs differs, owes ui" in message
    assert outcomes.read(tmp_path) == {}

    opened = [["AAAAA.1", "Alpha", "Beta"], ["BBBBB", "Beta"]]
    outcomes.record([], 3, 2, opened=opened, sources=made)
    assert outcomes.read(tmp_path) == {
        "Alpha": outcomes.Row(
            "Alpha",
            "Standard",
            "misses 2",
            "all",
            "confirmed",
            "alike 4",
            ("AAAAA.1",),
        ),
        "Beta": outcomes.Row(
            "Beta",
            "Standard",
            "enough",
            "all",
            "none",
            "differs",
            ("AAAAA.1", "BBBBB"),
        ),
    }


def test_a_card_recorded_again_keeps_one_row(tmp_path: Path) -> None:
    made = sources(
        tmp_path,
        checked("Alpha", unrecorded={"Alpha": 3}),
        pair("Alpha", pairs=0, failed=1),
    )
    first = outcomes.record(["Alpha"], 3, 2, opened=[["AAAAA", "Alpha"]], sources=made)
    row = outcomes.read(tmp_path)["Alpha"]
    assert (row.rulings, row.pairs) == ("3 missing", "failed")

    # In a later batch, after a repair.
    made = sources(tmp_path, checked("Alpha", "Gamma"), pair("Alpha"), pair("Gamma", pairs=0))
    second = outcomes.record(["Gamma", "Alpha"], 4, 1, level="Deep", sources=made)
    assert set(first) < set(second)
    rows = outcomes.read(tmp_path)
    assert sorted(rows) == ["Alpha", "Gamma"]
    assert rows["Alpha"].open == () and rows["Gamma"].pairs == "none possible"
    assert all(outcomes.settled(r, "nothing") for r in rows.values())

    # A single card, measured again where its row stands.
    assert outcomes.record(["Alpha"], sources=made) == first

    # A new fault needs a ticket named again, whatever the row held before.
    made = sources(tmp_path, checked("Alpha"), pair("Alpha", differs=["life"]))
    outcomes.record(["Alpha"], opened=[["AAAAA", "Alpha"]], sources=made)
    with pytest.raises(ValueError, match="Alpha: pairs differs"):
        outcomes.record(["Alpha"], sources=made)


def test_what_nothing_measured_is_never_good(tmp_path: Path) -> None:
    made = sources(tmp_path, None)
    outcomes.record(["Alpha"], 3, 2, sources=made)
    row = outcomes.read(tmp_path)["Alpha"]
    assert (row.scenarios, row.rulings, row.oracle, row.pairs) == (
        "not measured",
    ) * 4
    assert not outcomes.settled(row, "reviewed")


def test_a_packet_older_than_a_card_is_refused(tmp_path: Path) -> None:
    made = sources(tmp_path, checked("Alpha"), pair("Alpha"))
    os.utime(card_file(tmp_path, "Alpha"))
    os.utime(tmp_path / "packet.json", ns=(1, 1))
    with pytest.raises(ValueError, match="older than the file of Alpha"):
        outcomes.record(["Alpha"], 3, 2, sources=made)


def test_the_interface_follows_the_records(tmp_path: Path) -> None:
    card = record("Alpha")
    missing = {"flying": 5}
    made = sources(tmp_path, checked("Alpha"), pair("Alpha"))
    outcomes.record(["Alpha"], 3, 2, sources=made)
    row = outcomes.read(tmp_path)["Alpha"]

    before = outcomes.interface(card, {}, missing)
    assert before == "pending day 5" and not outcomes.settled(row, before)
    records = {"flying.json": {"covers": ["flying"]}}
    after = outcomes.interface(card, records, missing)
    assert after == "reviewed" and outcomes.settled(row, after)
    assert outcomes.interface(card, {}, {}) == "nothing"
