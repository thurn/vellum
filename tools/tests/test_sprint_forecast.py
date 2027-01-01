"""The sprint's forecast, over made-up money and work."""

from __future__ import annotations

from datetime import datetime, timedelta

import pytest

from vellum_tools.sprint import forecast

NOW: datetime = datetime.fromisoformat("2027-01-06T22:00:00-08:00")


def of(work: float) -> forecast.Forecast:
    """The forecast of `work` dollars against $10,000, all of it spent on tickets."""
    return forecast.forecast(10_000, {"Deep": work}, {"Deep": 1.0}, 500, 0)


@pytest.mark.parametrize(
    ("work", "verdict"),
    [(8_900, "fits"), (9_500, "cut"), (10_500, "short by $500")],
)
def test_the_work_left_against_the_money_left(work: float, verdict: str) -> None:
    found = of(work)

    assert found.verdict == verdict
    if verdict == "fits":
        assert not found.cuts
    else:
        assert found.cuts[0].startswith("depth")


def test_money_on_no_ticket_raises_the_work_left_at_the_same_share() -> None:
    found = forecast.forecast(10_000, {"Deep": 900}, {"Deep": 1.0}, 500, 100)

    assert found.work == pytest.approx(900 * 500 / 400)


def test_an_input_that_was_not_measured_gives_no_verdict() -> None:
    assert forecast.forecast(None, {"Deep": 1}, {"Deep": 1}, 5, 0).verdict is None
    assert forecast.forecast(100, None, {"Deep": 1}, 5, 0).verdict is None
    assert forecast.forecast(100, {"Deep": 1}, {"Deep": 1}, None, 0).verdict is None
    # Nothing was spent on a ticket, so the share of the rest is unknown.
    assert forecast.forecast(100, {"Deep": 1}, {"Deep": 1}, 5, 5).verdict is None


def test_the_money_left_is_the_unused_share_of_every_week_until_the_end() -> None:
    account = forecast.Account(1000, 90, used=40, resets=NOW + timedelta(days=3))

    # 50 points of this week, one whole week and half of the last.
    found = forecast.money_left({"a": account}, NOW, NOW + timedelta(days=13.5))

    assert found == pytest.approx(500 + 900 + 450)


def test_an_account_without_a_reading_of_its_week_has_unknown_money() -> None:
    end = NOW + timedelta(days=13)
    ended = forecast.Account(1000, 90, used=40, resets=NOW - timedelta(hours=1))

    assert forecast.money_left({"a": forecast.Account(1000, 90)}, NOW, end) is None
    assert forecast.money_left({"a": ended}, NOW, end) is None


def test_a_kind_takes_its_average_after_three_units() -> None:
    planned = {"Deep": 6.0, "Plain": 2.8, "family": 16.0, "record": 24.0}

    found = forecast.prices(
        planned, {"Deep": [7, 8, 9], "Plain": [9, 9], "family": [20, 20, 20]}
    )

    assert (found["Deep"], found["Plain"], found["family"]) == (8, 2.8, 20)
    # Records cost a quarter more than planned, so one without a level does too.
    assert found["record"] == pytest.approx(30)
