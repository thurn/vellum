"""Which account `dollars --by account` counts each dollar under.

A cloud session's transcript is imported as the rows of a machine named `cloud-<session>`,
under the provider `claude` whichever account ran it, so its windows take the account of
its reported requests (`ignite_cloud_usage`). A session with no imported transcript has no
window: its reported requests are counted instead. The requests of an imported session are
never added again.
"""

from __future__ import annotations

import sqlite3
from collections.abc import Iterable
from dataclasses import dataclass

from .facts import Facts, Window
from .scope import Scope

MACHINE = "cloud-"
UNKNOWN = "(unknown)"


@dataclass(frozen=True)
class CloudRequest:
    account: str
    model: str
    tokens: int
    # None for a model with no price.
    dollars: float | None


@dataclass(frozen=True)
class Accounts:
    # The account of each cloud session, by the name of its machine.
    machines: dict[str, str]
    # The requests of the sessions with no imported transcript.
    requests: list[CloudRequest]

    def of(self, w: Window) -> str:
        """The account of a window: a local session's provider."""
        if w.host.startswith(MACHINE):
            return self.machines.get(w.host, UNKNOWN)
        return w.provider

    def add(self, found: dict[str, list[float]], unpriced: dict[str, float]) -> None:
        """Adds each request's tokens and dollars to its account's row of `found`, or its
        tokens to `unpriced` under its model."""
        for request in self.requests:
            if request.dollars is None:
                unpriced[request.model] += request.tokens
            else:
                row = found[request.account]
                row[0] += request.tokens
                row[1] += request.dollars


def accounts(db: sqlite3.Connection, facts: Facts, scope: Scope) -> Accounts:
    """The cloud sessions' accounts, and the requests made in `scope`'s range by its tickets
    in sessions with no transcript. No machine of ours ran those, so a `host` filter leaves
    none."""
    machines = {
        MACHINE + str(session): str(account)
        for session, account in db.execute(
            "SELECT DISTINCT session, account FROM ignite_cloud_usage "
            "WHERE account IS NOT NULL"
        )
    }
    if scope.host is not None:
        return Accounts(machines, [])
    imported = {w.host for w in facts.windows}
    beads = facts.cohort(scope)
    found: Iterable[tuple[object, ...]] = db.execute(
        """SELECT session, account, ticket, model, at,
            input_tokens + cache_write_tokens + cache_read_tokens + output_tokens, dollars
        FROM ignite_cloud_usage"""
    )
    return Accounts(
        machines,
        [
            CloudRequest(
                UNKNOWN if account is None else str(account),
                str(model),
                int(str(tokens)),
                None if dollars is None else float(str(dollars)),
            )
            for session, account, ticket, model, at, tokens, dollars in found
            if MACHINE + str(session) not in imported
            and scope.range.holds(str(at))
            and (beads is None or ticket in beads)
        ],
    )
