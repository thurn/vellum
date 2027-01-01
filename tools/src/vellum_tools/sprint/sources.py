"""What `just sprint report` reads: git, the tickets, the efficiency store and the card files.

Each reader raises `Missing` when it can't answer. The efficiency store holds the accounts'
weekly readings, the dollars of each cloud request and the refused landings. A cloud session
has no store of its own, so there each question runs on the hub's machine.
"""

from __future__ import annotations

import json
import os
import subprocess
from collections.abc import Callable, Sequence
from dataclasses import dataclass, field
from datetime import UTC, datetime
from pathlib import Path
from typing import Any, cast

from .. import bugs, card_files, card_store, paths
from . import calendar, depth, plan

Json = dict[str, Any]
# The kinds of ticket, by their `sprint:` label.
KINDS: tuple[str, ...] = (
    "design",
    "vocabulary",
    "build",
    "review",
    "cards",
    "oracle",
    "coverage",
    "audit",
    "guard",
    "repair",
    "close",
    "steward",
)
ACCOUNTS: tuple[str, ...] = ("claude-b", "claude-c")


class Missing(Exception):
    """An input that can't be read, and why."""


def run_command(command: list[str], cwd: Path) -> str:
    try:
        result = subprocess.run(
            command,
            cwd=cwd,
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
    except OSError as error:
        raise Missing(f"{command[0]}: {error}") from error
    if result.returncode:
        lines = (result.stderr or result.stdout).strip().splitlines()
        said = lines[0] if lines else f"exit {result.returncode}"
        raise Missing(f"{' '.join(command[:3])}: {said}")
    return result.stdout


def _parsed(text: str, source: str) -> Any:
    try:
        return json.loads(text)
    except ValueError as error:
        raise Missing(f"{source}: not JSON: {error}") from error


def read_tickets(repo: Path = paths.REPO) -> list[Json]:
    """The sprint's tickets with their comments. All tickets together are larger than the
    hub sends in one response, so this lists those with the sprint's labels and what is
    under its epics, and shows them in groups."""

    def ticket(*args: str) -> list[Json]:
        out = run_command(["ignite", "ticket", *args, "--json"], repo)
        found = _parsed(out, f"ignite ticket {args[0]}")
        # `show` of a single ticket answers with that ticket alone.
        return cast(list[Json], found if isinstance(found, list) else [found])

    listed: dict[str, Json] = {}
    for label in ("sprint:proven", *(f"sprint:{kind}" for kind in KINDS)):
        for found in ticket("list", "--label", label, "--all"):
            listed[str(found["id"])] = found
    for epic in [i for i, t in listed.items() if t["type"] == "epic"]:
        for found in ticket("list", "--ancestor", epic, "--all"):
            listed[str(found["id"])] = found
    ids = list(listed)
    return [
        shown
        for first in range(0, len(ids), 50)
        for shown in ticket("show", *ids[first : first + 50], "--comments")
    ]


def _utc(moment: datetime) -> str:
    return moment.astimezone(UTC).strftime("%Y-%m-%dT%H:%M:%S")


class Store:
    """The efficiency store. The first question brings it up to date."""

    def __init__(self, repo: Path = paths.REPO) -> None:
        self.repo = repo
        self.ingested = False

    def sql(self, query: str) -> list[list[Any]]:
        cloud = bool(os.environ.get("IGNITE_CLOUD_TOKEN"))
        command = ["ignite", "delegate"] if cloud else ["just"]
        fresh = ["--no-ingest"] if self.ingested else []
        out = run_command(
            [*command, "efficiency", "sql", query, *fresh, "--json"], self.repo
        )
        self.ingested = True
        # `ignite delegate` may print its own lines before the answer.
        answer = _parsed(out[max(out.find("{"), 0) :], "efficiency sql")
        return cast(list[list[Any]], answer["rows"])

    def costs(
        self, since: datetime, until: datetime
    ) -> list[tuple[str, str, float]]:
        """The dollars of each ticket on each account, from the cloud's requests."""
        rows = self.sql(
            "SELECT ticket, account, SUM(dollars) FROM ignite_cloud_usage "
            f"WHERE at >= '{_utc(since)}' AND at < '{_utc(until)}' "
            "GROUP BY ticket, account"
        )
        return [(str(t), str(a), float(d)) for t, a, d in rows if d is not None]

    def readings(self) -> dict[str, tuple[float, datetime, datetime]]:
        """Each account's last reading of its week: percent used, reset and time."""
        providers = ", ".join(f"'{name}'" for name in ACCOUNTS)
        rows = self.sql(
            "SELECT provider, percent_used, resets_at, MAX(at) FROM plan_usage "
            f"WHERE provider IN ({providers}) AND window = 'Weekly · all models' "
            "GROUP BY provider"
        )
        return {
            str(name): (
                float(used),
                datetime.fromisoformat(str(resets)),
                datetime.fromisoformat(str(at)),
            )
            for name, used, resets, at in rows
            if resets is not None
        }

    def refusals(self, since: datetime, until: datetime) -> list[tuple[str, str]]:
        rows = self.sql(
            "SELECT ticket, family FROM ignite_records WHERE verb = 'land-refusal' "
            f"AND at >= '{_utc(since)}' AND at < '{_utc(until)}'"
        )
        return [(str(row[0]), str(row[1])) for row in rows]


def card_paths() -> dict[str, str]:
    """The file of each implemented card, from the repository's root."""
    return {
        name: path.relative_to(paths.REPO).as_posix()
        for name, path in card_files.implemented().items()
    }


def card_records(names: Sequence[str]) -> dict[str, Json]:
    with card_store.Store(card_store.STORE) as opened:
        return dict(zip(names, opened.cards(list(names))))


def levels() -> Callable[[str], str]:
    return depth.read().level


def filed() -> plan.Filed:
    try:
        return plan.filed()
    except bugs.TicketError as error:
        raise Missing(str(error)) from error


@dataclass(frozen=True)
class Sources:
    repo: Path = paths.REPO
    sprint: Path = calendar.SPRINT
    tickets: Callable[[], list[Json]] = read_tickets
    store: Store = field(default_factory=Store)
    filed: Callable[[], plan.Filed] = filed
    card_paths: Callable[[], dict[str, str]] = card_paths
    card_records: Callable[[Sequence[str]], dict[str, Json]] = card_records
    levels: Callable[[], Callable[[str], str]] = levels

    def git(self, *args: str) -> str:
        return run_command(["git", *args], self.repo)

    def revision(self, moment: datetime) -> str:
        """The last commit made before `moment`."""
        found = self.git(
            "rev-list", "-1", f"--before={moment.isoformat()}", "HEAD"
        ).strip()
        if not found:
            raise Missing(f"git has no commit before {moment.isoformat()}")
        return found

    def matching(self, revision: str, pattern: str) -> set[str]:
        """The card files that have a line matching `pattern` at `revision`."""
        try:
            out = self.git(
                "grep", "-l", "-E", pattern, revision, "--", "engine/cards"
            )
        except Missing as error:
            # `git grep` exits 1 and says nothing when no file matches.
            if str(error).endswith("exit 1"):
                return set()
            raise
        return {line.split(":", 1)[1] for line in out.splitlines()}
