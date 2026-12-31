"""Cloud sessions' reported tokens: the hub's `cloud_usage` rows as ingest reads them, from
its database or over the network, what `ticket` and `dollars --by account` make of them.
"""

from __future__ import annotations

import json
import sqlite3
from collections.abc import Callable, Sequence
from contextlib import closing
from pathlib import Path

import pytest

from vellum_efficiency import claude, cli, ignite, ingest, paths, store, tokens
from tests.hub_server import FleetHub
from tests.synthetic import CHECKOUT, PROJECT, Transcript
from tests.test_queries import usage
from tests.test_ignite import ENACT, HOST, at, fleet_ingest, hub, query

# The fixture the tests take, imported so that pytest finds it here.
__all__ = ["hub"]

pytestmark: pytest.MarkDecorator = pytest.mark.usefixtures("utc_days")


def cloud_request(request: str, stored: str, model: str) -> dict[str, object]:
    """A million tokens of each class, as the hub's `cloud_usage` holds them."""
    return {
        "session": "cse_1",
        "request": request,
        "ticket": "p.1",
        "model": model,
        "at": at(10, 0),
        "input_tokens": 1_000_000,
        "output_tokens": 1_000_000,
        "cache_creation_input_tokens": 1_000_000,
        "cache_read_input_tokens": 1_000_000,
        "stored_at": stored,
    }


def store_request(hub: sqlite3.Connection, row: dict[str, object]) -> None:
    marks = ", ".join(f":{c}" for c in row)
    hub.execute(f"INSERT INTO cloud_usage ({', '.join(row)}) VALUES ({marks})", row)
    hub.commit()


def test_a_cloud_ticket_shows_the_tokens_its_sessions_reported(
    hub: sqlite3.Connection, capsys: pytest.CaptureFixture[str]
) -> None:
    store_request(hub, cloud_request("a", at(10, 1), "claude-sonnet-5-6"))
    assert cli.main(["ingest"]) == 0
    found = query(capsys, "ticket", "p.1")["cloud"]
    # $2 input, $10 output, $2.50 cache write and $0.10 cache read per million.
    assert isinstance(found, dict)
    assert (found["requests"], found["dollars"], found["lower_bound"]) == (
        1,
        14.6,
        False,
    )
    # A later report adds to it, and a model with no price makes it a lower bound. The hub
    # deleting a request it already gave does not lose it.
    hub.execute("DELETE FROM cloud_usage")
    store_request(hub, cloud_request("b", at(10, 2), "claude-unknown"))
    assert cli.main(["ingest"]) == 0
    found = query(capsys, "ticket", "p.1")["cloud"]
    assert isinstance(found, dict)
    assert (found["requests"], found["dollars"], found["lower_bound"]) == (
        2,
        14.6,
        True,
    )


def test_a_report_written_late_is_still_read(
    hub: sqlite3.Connection, capsys: pytest.CaptureFixture[str]
) -> None:
    store_request(hub, cloud_request("a", at(10, 5), "claude-sonnet-5-6"))
    assert cli.main(["ingest"]) == 0
    store_request(hub, cloud_request("slow", at(10, 4), "claude-sonnet-5-6"))
    store_request(hub, cloud_request("b", at(10, 6), "claude-sonnet-5-6"))
    assert cli.main(["ingest"]) == 0
    found = query(capsys, "ticket", "p.1")["cloud"]
    assert isinstance(found, dict)
    assert found["requests"] == 3


def test_a_price_change_reprices_stored_cloud_requests(
    hub: sqlite3.Connection,
    capsys: pytest.CaptureFixture[str],
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    prices: Path = tmp_path / "prices.json"
    monkeypatch.setattr(tokens, "table_path", lambda: prices)

    def price(dollars: float) -> None:
        classes = ("input", "cache_write", "cache_write_1h", "cache_read", "output")
        table = {
            "as_of": "2026-11-01",
            "source": "https://example.invalid",
            "models": {"claude-x": dict.fromkeys(classes, dollars)},
        }
        prices.write_text(json.dumps({"tables": [table]}), encoding="utf-8")
        assert cli.main(["ingest"]) == 0

    store_request(hub, cloud_request("a", at(10, 1), "claude-x"))
    for dollars in (1.0, 2.0):
        price(dollars)
        found = query(capsys, "ticket", "p.1")["cloud"]
        assert isinstance(found, dict)
        assert found["dollars"] == 4 * dollars


def spent_by(found: dict[str, object]) -> dict[str, float]:
    rows = found["rows"]
    assert isinstance(rows, list)
    return {str(r["name"]): float(r["dollars"]) for r in rows}


def test_dollars_by_account_counts_each_cloud_session_once(
    hub: sqlite3.Connection,
    capsys: pytest.CaptureFixture[str],
    tmp_path: Path,
) -> None:
    # `cse_1` uploaded its transcript, which arrives as a machine of its own; `cse_2` did
    # not, and ran where the hub recorded no account.
    (
        Transcript(tmp_path / "cloud" / PROJECT / "t2.jsonl")
        .bash(at(10, 0, 1), "m8", "c1", f"{ENACT} start p.1")
        .result(at(10, 0, 2), "c1", '{"bead": "p.1"}')
        .request(at(10, 1), "m9", usage(20_000, 300), model="claude-sonnet-5-6")
        .save()
    )
    # A local session, which the fixture's sources read.
    (
        Transcript(tmp_path / "projects" / PROJECT / "t3.jsonl")
        .request(at(11, 0), "m10", usage(20_000, 300), model="claude-sonnet-5-6")
        .save()
    )
    with closing(store.open_store(paths.store())) as db:
        source = claude.Transcripts(tmp_path / "cloud", CHECKOUT, "cloud-cse_1")
        ingest.ingest(db, [source], "cloud-cse_1")
    hub.execute("INSERT INTO transcript_sessions VALUES ('cse_1', 'claude-b')")
    store_request(hub, cloud_request("a", at(10, 1), "claude-sonnet-5-6"))
    other = cloud_request("b", at(10, 2), "claude-sonnet-5-6") | {"session": "cse_2"}
    store_request(hub, other)
    assert cli.main(["ingest"]) == 0
    with closing(store.open_read_only(paths.store())) as db:
        assert db.execute(
            "SELECT session, account FROM ignite_cloud_usage ORDER BY session"
        ).fetchall() == [("cse_1", "claude-b"), ("cse_2", None)]
        (uploaded,) = db.execute(
            "SELECT sum(dollars) FROM requests WHERE host = 'cloud-cse_1'"
        ).fetchone()
    transcripts = spent_by(query(capsys, "dollars", "--by", "model"))
    found = spent_by(query(capsys, "dollars", "--by", "account"))
    assert set(found) == {"claude", "claude-b", "(unknown)"}
    assert found["claude-b"] == pytest.approx(float(uploaded), abs=0.01)
    assert found["(unknown)"] == 14.6
    assert sum(found.values()) == pytest.approx(
        sum(transcripts.values()) + 14.6, abs=0.02
    )
    chosen = spent_by(
        query(capsys, "dollars", "--by", "account", "--provider", "claude-b")
    )
    assert set(chosen) == {"claude-b"}
    local = spent_by(query(capsys, "dollars", "--by", "account", "--host", HOST))
    assert set(local) == {"claude"}
    # The ticket filters choose reported requests by their ticket.
    under = spent_by(query(capsys, "dollars", "--by", "account", "--epic", "p.1"))
    assert under["(unknown)"] == 14.6
    under = spent_by(query(capsys, "dollars", "--by", "account", "--epic", "p.2"))
    assert "(unknown)" not in under


def test_an_upgraded_store_reads_the_accounts_of_the_requests_it_holds(
    hub: sqlite3.Connection, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    hub.execute("INSERT INTO transcript_sessions VALUES ('cse_1', 'claude-b')")
    store_request(hub, cloud_request("a", at(10, 1), "claude-sonnet-5-6"))
    (upgrade,) = (
        n for n, sql in enumerate(store.MIGRATIONS) if "COLUMN account" in sql
    )
    rows_now: Callable[[Sequence[object]], tuple[list[ingest.Row], int]] = (
        ignite.usage_rows
    )

    def rows_then(found: Sequence[object]) -> tuple[list[ingest.Row], int]:
        rows, skipped = rows_now(found)
        return [
            (t, {k: v for k, v in row.items() if k != "account"}) for t, row in rows
        ], skipped

    path: Path = tmp_path / "old.sqlite"
    with monkeypatch.context() as legacy:
        legacy.setattr(store, "MIGRATIONS", store.MIGRATIONS[:upgrade])
        legacy.setattr(ignite, "usage_rows", rows_then)
        with closing(store.open_store(path)) as old:
            ingest.ingest(old, ignite.sources(paths.cache_root(), HOST), HOST)
    with closing(store.open_store(path)) as db:
        ingest.ingest(db, ignite.sources(paths.cache_root(), HOST), HOST)
        assert db.execute(
            "SELECT account, round(dollars, 2) FROM ignite_cloud_usage"
        ).fetchall() == [("claude-b", 14.6)]


def test_fleet_ingest_reads_cloud_usage_once(fleet_hub: FleetHub, cache: Path) -> None:
    fleet_hub.usage = [
        cloud_request(name, at(10, minute), "claude-sonnet-5-6")
        for minute, name in enumerate("abcde")
    ]
    fleet_hub.usage[0]["account"] = "claude-b"
    db, sources = fleet_ingest(fleet_hub, cache)
    with closing(db):
        ingest.ingest(db, sources, "cygnus")
        ingest.ingest(db, sources, "cygnus")
        assert db.execute(
            "SELECT count(*), round(sum(dollars), 2) FROM ignite_cloud_usage"
        ).fetchone() == (5, 73.0)
        assert db.execute(
            "SELECT count(account), max(account) FROM ignite_cloud_usage"
        ).fetchone() == (1, "claude-b")
