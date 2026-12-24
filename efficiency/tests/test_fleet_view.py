"""The fleet metrics (`just efficiency fleet`) over a small synthetic store: each day's value
covers the 7 days before it, and the price index chains from one trailing week to the next.
"""

from __future__ import annotations

from datetime import date, timedelta
from pathlib import Path

import pytest

from vellum_efficiency import paths, store
from tests.test_cpu import _seed_record, _seed_ticket, query
from tests.test_token_index import OPUS, seed_request

FIRST = date(2026, 11, 20)
DAYS = 17  # 2026-11-20 to 2026-12-06
COSTLIER = date(2026, 12, 5)


def seed(conn: object) -> None:
    """Each day: three `rust` checks at 1 T (2 T on `COSTLIER`), three Opus requests at $1
    and one delivered landing."""
    for n in range(DAYS):
        day = FIRST + timedelta(days=n)
        t_instr = 2.0 if day == COSTLIER else 1.0
        for k in range(3):
            moment = f"{day.isoformat()}T1{k}:00:00Z"
            _seed_record(
                conn,  # type: ignore[arg-type]
                3 * n + k + 1,
                session="worker-1",
                klass="agent",
                verb="check",
                instructions=t_instr * 1e12,
                at_time=moment,
            )
            seed_request(conn, f"{day}-{k}", moment, OPUS, 1.0)  # type: ignore[arg-type]
        _seed_ticket(conn, f"D{n}", landed_at=f"{day.isoformat()}T12:30:00Z")  # type: ignore[arg-type]


def test_the_fleet_metrics_are_trailing_weeks_by_day(
    tmp_path: Path, cache: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    conn = store.open_store(paths.store())
    with conn:
        seed(conn)
    conn.close()

    found = query(capsys, "fleet")
    metrics = {m["name"]: m for m in found["metrics"]}  # type: ignore[union-attr]
    assert list(metrics) == [
        "cpu-price",
        "cpu-per-landing",
        "token-price",
        "dollars-per-landing",
        "repairs-per-100",
        "land-minutes",
    ]
    cpu = metrics["cpu-price"]
    # The first window is the first whole day's week, 2026-11-21 to 2026-11-27, dated by
    # the day after it; the last ends with 2026-12-05.
    assert [p["at"][:10] for p in cpu["points"]][0] == "2026-11-28"
    assert [p["at"][:10] for p in cpu["points"]][-1] == "2026-12-06"
    assert [p["value"] for p in cpu["points"]][:-1] == [100.0] * 8
    # The last week holds 18 checks at 1 T and 3 at 2 T against 21 at 1 T: 24 / 21.
    assert cpu["latest"] == 114.3
    assert cpu["change_percent"] == 14.3
    assert metrics["cpu-per-landing"]["latest"] == 3.4
    assert metrics["token-price"]["latest"] == 100.0
    assert metrics["dollars-per-landing"]["latest"] == 3.0
    assert metrics["repairs-per-100"]["latest"] == 0.0

    assert metrics["land-minutes"]["points"] == []

    one = query(capsys, "fleet", "cpu-price")
    assert one["metric"] == "cpu-price"
    assert [m["name"] for m in one["metrics"]] == ["cpu-price"]  # type: ignore[union-attr]


def test_land_duration_times_the_command_that_landed_each_ticket(
    tmp_path: Path, cache: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    conn = store.open_store(paths.store())
    # (ticket, the record's end, its seconds), all on 2026-12-05.
    rows = (
        # D15 lands at 12:30. Its first attempt fails; the one that lands it starts at 12:10
        # and gates twice, two minutes apart.
        ("by-d15", "11:00:00", 600.0),
        ("by-d15", "12:15:00", 300.0),
        ("by-d15", "12:29:00", 720.0),
        # SLOW is a repair that takes 40 minutes.
        ("by-slow", "14:40:00", 2400.0),
        # EXPRESS lands hours after its only recorded command, by one that wrote no records.
        ("by-express", "15:00:00", 600.0),
    )
    with conn:
        seed(conn)
        _seed_ticket(conn, "SLOW", landed_at="2026-12-05T14:40:00Z", repair=1)
        _seed_ticket(conn, "EXPRESS", landed_at="2026-12-05T19:00:00Z")
        for n, (ticket, ended, seconds) in enumerate(rows):
            _seed_record(
                conn,
                1000 + n,
                ticket=ticket,
                session=f"lander-{ticket}",
                klass="land",
                verb="check",
                wall_s=seconds,
                at_time=f"2026-12-05T{ended}Z",
            )
    conn.close()

    found = query(capsys, "fleet", "land-minutes")
    (metric,) = found["metrics"]  # type: ignore[misc]
    # D15 took 20 minutes and SLOW 40.
    assert metric["points"] == [{"at": "2026-12-06T00:00:00Z", "value": 30.0}]
    assert metric["unit"] == "min"
