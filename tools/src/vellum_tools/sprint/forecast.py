"""Does the work that is left fit in the money that is left? Pure: every input is passed in.

The money left is each account's unused quota until the sprint ends. The work left is every
unit not yet finished, at its price. An input that is `None` wasn't measured, and then so is
the answer: a number that can't be read is never 0.
"""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from datetime import datetime, timedelta

WEEK = timedelta(days=7)
# The work left may cost this share of the money left before cuts start.
FITS = 0.9
# A kind is priced at the plan's figure until this many of its units have finished.
ENOUGH = 3
# A mechanic whose record has no level yet. Its planned price holds its share of the design
# and the review.
RECORD = "record"
RECORD_LEVELS: tuple[str, ...] = ("signature", "family", "quiet")
# What is cut, and in which order, when the work costs more than 90% of the money.
CUTS: tuple[str, ...] = (
    "depth of reading, down to its floor",
    "separate records for interactions that one record can cover",
    "a second comparison of an interaction that already matched",
    "guards, vocabulary and oracle gaps",
    "Signature effects",
)


@dataclass(frozen=True)
class Account:
    # What a whole week is worth in dollars, and the percentage at which the account stops.
    week: float
    stop: float
    # The last reading of its week: the percentage used and when the week ends.
    used: float | None = None
    resets: datetime | None = None


def _before(end: datetime, week_start: datetime) -> float:
    """The share of the week from `week_start` that lies before `end`."""
    return min(max((end - week_start) / WEEK, 0.0), 1.0)


def money_left(
    accounts: Mapping[str, Account], now: datetime, end: datetime
) -> float | None:
    """The dollars the accounts still have until `end`: for each week that starts before it,
    the week's worth times the unused share up to the stop percentage."""
    total = 0.0
    for account in accounts.values():
        if account.used is None or account.resets is None or account.resets <= now:
            return None
        share = account.stop * _before(end, account.resets - WEEK)
        total += account.week * max(share - account.used, 0.0) / 100
        start = account.resets
        while start < end:
            total += account.week * account.stop * _before(end, start) / 100
            start += WEEK
    return total


def prices(
    planned: Mapping[str, float], finished: Mapping[str, Sequence[float]]
) -> dict[str, float]:
    """The price of each kind: the plan's until `ENOUGH` units of it finished, then their
    average. `finished` holds the dollars of each finished unit.

    No mechanic has a level before its record lands, so the price of a `RECORD` follows the
    records that did land: the plan's figure times what they cost over what was planned for
    them."""
    out = dict(planned)
    for kind, costs in finished.items():
        if len(costs) >= ENOUGH and kind in out:
            out[kind] = sum(costs) / len(costs)
    done = [(kind, cost) for kind in RECORD_LEVELS for cost in finished.get(kind, ())]
    if len(done) >= ENOUGH:
        spent = sum(cost for _, cost in done)
        out[RECORD] = planned[RECORD] * spent / sum(planned[kind] for kind, _ in done)
    return out


@dataclass(frozen=True)
class Forecast:
    work: float | None
    money: float | None
    # `fits`, `cut`, `short by $n`, or None when it wasn't measured.
    verdict: str | None

    @property
    def cuts(self) -> tuple[str, ...]:
        return () if self.verdict in (None, "fits") else CUTS


def forecast(
    money: float | None,
    units: Mapping[str, float] | None,
    price: Mapping[str, float] | None,
    spent: float | None,
    off_ticket: float | None,
) -> Forecast:
    """`units` is how many units of each kind are left, a daily amount counted once for each
    day. `spent` is what the sprint's accounts spent so far, and `off_ticket` the part on no
    ticket of the sprint, which the work left carries at the same share."""
    work = None
    if units is not None and price is not None:
        if spent is not None and off_ticket is not None and spent > off_ticket:
            listed = sum(count * price[kind] for kind, count in units.items())
            work = listed * spent / (spent - off_ticket)
    if work is None or money is None:
        return Forecast(work, money, None)
    if work <= FITS * money:
        verdict = "fits"
    elif work <= money:
        verdict = "cut"
    else:
        verdict = f"short by ${work - money:,.0f}"
    return Forecast(work, money, verdict)
