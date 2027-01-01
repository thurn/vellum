"""`just sprint report`, over made-up commits, tickets, usage and refusals."""

from __future__ import annotations

import json
import subprocess
from datetime import datetime, timedelta
from pathlib import Path
from typing import Any

from vellum_tools.sprint import plan, report

Json = dict[str, Any]
START: str = "2027-01-03T22:00:00-08:00"
# 8:00 PM of day 2.
NOW: datetime = datetime.fromisoformat("2027-01-05T20:00:00-08:00")
LINE: str = "// Provisional (ui): nobody has looked at it.\n"


def commit(repo: Path, at: str, files: dict[str, str]) -> None:
    for name, contents in files.items():
        path = repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(contents)
    env = {"GIT_COMMITTER_DATE": at, "GIT_AUTHOR_DATE": at, "PATH": "/usr/bin:/bin"}
    identity = ["-c", "user.name=t", "-c", "user.email=t@example.invalid"]
    for command in (["add", "-A"], [*identity, "commit", "-qm", "x", "--no-verify"]):
        subprocess.run(["git", *command], cwd=repo, env=env, check=True)


def repository(root: Path) -> Path:
    """Day 1 settles one card of three, day 2 another, and records three bugs."""
    subprocess.run(["git", "init", "-q", str(root)], check=True)
    cards = {f"engine/cards/c/abc/{n}.rs": f"{LINE}card {n}\n" for n in "xyz"}
    calendar = {
        "start": START,
        "batch": 50,
        "days": [
            {"day": n, "family": "f", "mechanics": [], "themes": [], "size": n * 10}
            for n in (1, 2, 3)
        ],
    }
    sprint = {"data/proven-sprint.json": json.dumps(calendar)}
    commit(
        root,
        "2027-01-01T12:00:00-08:00",
        {**cards, **sprint, "docs/bugs.md": "# Bug history\n"},
    )
    commit(root, "2027-01-04T12:00:00-08:00", {"engine/cards/c/abc/x.rs": "card x\n"})
    history = "# Bug history\n" + "".join(
        f"- bug {n}. Class:\n  stale.\n" for n in range(3)
    )
    commit(
        root,
        "2027-01-05T12:00:00-08:00",
        {
            "engine/cards/c/abc/y.rs": "card y\nmore\n",
            "docs/bugs.md": history,
            "client/a.rs": "one\ntwo\n",
        },
    )
    return root


def tickets() -> list[Json]:
    at = "2027-01-05T18:00:00.000Z"
    critic = (
        "critic: role token round 1: 1 pass, 2 note, 3 fail, 4 pass, 5 pass, "
        "6 pass, 7 note, 8 pass"
    )
    return [
        {"id": "EAAAA", "labels": ["sprint:proven"]},
        {
            "id": "EAAAA.1",
            "parent": "EAAAA",
            "labels": ["sprint:judge"],
            "close_reason": f"Judged.\n{critic}",
            "closed_at": at,
        },
        {
            "id": "EAAAA.2",
            "parent": "EAAAA",
            "labels": [],
            "comments": [{"at": at, "text": f"{report.REVERTED} checks failed."}],
        },
        {
            "id": "TOTHER",
            "labels": ["tier:light"],
            "comments": [{"at": at, "text": f"{report.REVERTED} checks failed."}],
        },
    ]


class Store(report.Store):
    """$6 of card work by `claude-b` on each day, and two refusals."""

    def __init__(self, accounts: bool = True) -> None:
        super().__init__()
        self.accounts = accounts

    def dollars(self, by: str, kind: str, since: datetime) -> Json:
        if by == "account" and not self.accounts:
            raise report.Missing("no such column: account")
        days = (NOW - since) // timedelta(days=1) + 1
        total = 6.0 * days if kind == "cards" else 0.0
        name = "claude-b" if by == "account" else "cache read"
        rows = [{"name": name, "dollars": total}] if total else []
        return {"rows": rows, "total": {"dollars": total}}

    def refusals(self, period: report.Period) -> list[tuple[str, str]]:
        return [("by-aaaa.2", "failed-checks"), ("by-aaaa.2", "moved-tip")]


def fleet() -> Json:
    reset = NOW + timedelta(days=3.5)
    return {
        "usage": [
            {
                "provider": "claude-b",
                "label": "Weekly · all models",
                "percent_used": 60.0,
                "resets_at": str(int(reset.timestamp())),
            }
        ],
        "settings": {"providers": {"claude-b": {"stop_percent": 98}}},
    }


def sources(root: Path, **changes: Any) -> report.Sources:
    given: dict[str, Any] = {
        "repo": root,
        "sprint": root / "data" / "proven-sprint.json",
        "tickets": tickets,
        "fleet": fleet,
        "store": Store(),
        "filed": plan.Filed,
    }
    return report.Sources(**{**given, **changes})


def test_the_day_and_the_sprint_so_far(tmp_path: Path) -> None:
    root = repository(tmp_path)
    (root / "data" / "client").mkdir()
    (root / report.WORDS).write_text('{"mulligan": 4, "scry": {"words": 8}}')

    found = report.gather(sources(root), None, NOW)

    today, sofar = found["today"], found["sprint"]
    assert found["day"] == 2
    assert (today["cards"], today["size"]) == (1, 20)
    assert (sofar["cards"], sofar["size"], found["provisional"]) == (2, 30, 1)
    assert today["dollars"]["total"] == 6.0
    assert sofar["dollars"]["by_account"] == {"claude-b": 12.0}
    assert sofar["dollars"]["by_kind"] == {"cards": 12.0}
    assert sofar["dollars"]["per_card"] == 6.0
    assert today["bugs"] == {"stale": 3}
    assert today["repeated"] == ["stale"]
    assert today["lines"]["client"] == (2, 0)
    assert today["lines"]["engine/cards"] == (1, 1)
    assert today["reverted"] == ["EAAAA.2"]
    assert today["refused"] == {"failed-checks": 1}
    assert today["critic"]["3"] == {"pass": 0, "note": 0, "fail": 1}
    assert found["weeks"]["claude-b"] == {"percent": 60.0, "from_line": 11.0}
    assert found["words"]["mean"] == 6.0
    assert list(found["checks"].values()) == [
        "missed",
        "missed",
        "not measured",
        "passed",
    ]
    # Only the second account has no reading.
    assert [line.split(":")[0] for line in found["missing"]] == ["week"]
    assert "cards reached: 1 of 20" in report.text(found)


def test_a_missing_source_is_named_and_the_rest_is_printed(tmp_path: Path) -> None:
    def unreachable() -> list[Json]:
        raise report.Missing("the hub does not answer")

    found = report.gather(
        sources(repository(tmp_path), tickets=unreachable, store=Store(accounts=False)),
        1,
        NOW,
    )

    assert found["today"]["cards"] == 1
    assert found["today"]["dollars"]["total"] == 6.0
    assert found["today"]["dollars"]["by_account"] is None
    assert found["today"]["reverted"] is None
    printed = report.text(found)
    assert "dollars by account: no such column: account" in printed
    assert "the hub does not answer" in printed
    assert f"{report.WORDS} does not exist" in printed
    assert "landings reverted: missing" in printed
    assert "cards reached: 1 of 10" in printed
