"""`just sprint report`, over made-up commits, tickets, cards and an efficiency store.

The made-up sprint holds the numbers of the example report in the plan.
"""

from __future__ import annotations

import json
import shutil
import subprocess
from datetime import datetime, timedelta
from pathlib import Path
from typing import Any

import pytest

from vellum_tools.sprint import measures, outcomes, plan, report, sources

Json = dict[str, Any]
START: datetime = datetime.fromisoformat("2027-01-03T22:00:00-08:00")
# 8:00 PM of day 3.
NOW: datetime = datetime.fromisoformat("2027-01-06T20:00:00-08:00")
SIZES: tuple[int, ...] = (600, 800, 1007)
CARDS: list[str] = [f"c{n:04}" for n in range(sum(SIZES))]
REACHED: int = 2312
SETTLED: int = 1498
PENDING: int = 611
# Mechanics that still lack a record, the first of which the pending cards have.
LACKING: list[str] = ["morph", *(f"mechanic {n}" for n in range(420))]
FAMILY: tuple[str, ...] = ("crew", "saddle", "cycle", "station")
QUIET: tuple[str, ...] = ("ward", "riot", "fear")


def path_of(name: str) -> str:
    return f"engine/cards/c/abc/{name}.rs"


def commit(repo: Path, at: str, files: dict[str, str]) -> str:
    for name, contents in files.items():
        path = repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(contents)
    env = {"GIT_COMMITTER_DATE": at, "GIT_AUTHOR_DATE": at, "PATH": "/usr/bin:/bin"}
    identity = ["-c", "user.name=t", "-c", "user.email=t@example.invalid"]
    for command in (["add", "-A"], [*identity, "commit", "-qm", "x", "--no-verify"]):
        subprocess.run(["git", *command], cwd=repo, env=env, check=True)
    head = subprocess.run(
        ["git", "rev-parse", "HEAD"],
        cwd=repo,
        capture_output=True,
        text=True,
        check=True,
    )
    return head.stdout.strip()


def rows() -> str:
    """The files of outcomes: 1,498 settled cards, 611 that wait for morph's record and 203
    with something open. Of the pairs, 1,961 are alike, 318 can't be played, 7 differ for
    two causes and 26 were not measured."""
    out = ["\t".join(outcomes.HEADER)]
    for n, name in enumerate(CARDS[:REACHED]):
        scenarios, pairs, ticket = "enough", "alike 2", "-"
        behind = n - SETTLED - PENDING
        if 0 <= behind < 7:
            pairs, ticket = "differs", f"TAAAA.{behind % 2}"
        elif 7 <= behind < 33:
            pairs, ticket = "not measured", "TBBBB"
        elif behind >= 33:
            scenarios, ticket = "misses 1", "TBBBB"
        elif n < 318:
            pairs = "none possible"
        out.append(
            "\t".join([name, "Plain", scenarios, "all", "confirmed", pairs, ticket])
        )
    return "\n".join(out) + "\n"


@pytest.fixture(scope="module")
def made_up(tmp_path_factory: pytest.TempPathFactory) -> tuple[Path, str]:
    """A repository whose cards lost their lines on day 3, and its starting commit."""
    root = tmp_path_factory.mktemp("sprint")
    subprocess.run(["git", "init", "-q", str(root)], check=True)
    settings = {
        "start": START.isoformat(),
        "batch": {"Deep": 25, "Standard": 50, "Plain": 100},
        "prices": {
            **{"Deep": 6, "Standard": 5, "Plain": 2.8, "record": 23.8},
            **{"signature": 38, "family": 16, "quiet": 5.5},
            **{"design": 50, "review": 12, "vocabulary": 25, "guard": 40},
            **{"oracle": 20, "repair": 35, "other": 18},
        },
        "accounts": {
            "claude-b": {"week": 2209, "stop": 99},
            "claude-c": {"week": 1200, "stop": 99},
        },
        "oracle_goal": 1200,
        "days": [
            {
                "day": n,
                "family": "Made up",
                "mechanics": LACKING if n == 3 else [],
                "themes": [],
                "size": SIZES[n - 1] if n <= 3 else 1,
            }
            for n in range(1, 32)
        ],
    }
    line = "// Provisional (ui): unseen.\n"
    gap = "// Provisional (oracle-gap): unconfirmed.\n"
    record = {
        f"data/client/mechanics/{name}.json": json.dumps(
            {"name": name, "covers": [name], "level": level, "interactions": []}
        )
        for level, names in (("family", FAMILY), ("quiet", QUIET))
        for name in names
    }
    start = commit(
        root,
        "2027-01-01T12:00:00-08:00",
        {
            **{path_of(name): line for name in CARDS},
            **{path_of(f"o{n:04}"): gap for n in range(1491)},
            **record,
            "data/proven-sprint.json": json.dumps(settings),
            "data/client/mechanics-missing.txt": "\n".join(LACKING) + "\n",
            "data/client/prompt-words.json": '{"mulligan": 4}',
            "docs/bugs.md": "# Bug history\n",
        },
    )
    commit(
        root,
        "2027-01-04T12:00:00-08:00",
        {path_of(f"o{n:04}"): gap for n in range(1491, 1496)},
    )
    commit(
        root,
        "2027-01-06T12:00:00-08:00",
        {
            **{path_of(name): "card\n" for name in CARDS[:REACHED]},
            **{path_of(f"o{n:04}"): "card\n" for n in range(8)},
            "data/proven/day-03/batch-01.tsv": rows(),
        },
    )
    return root, start


LANDED: str = "2027-01-06T08:00:00-08:00"


def ticket(ident: str, kind: str, **fields: Any) -> Json:
    return {
        "id": ident,
        "parent": "EAAAA",
        "labels": [f"sprint:{kind}"],
        "status": "closed",
        "landed_at": LANDED,
        **fields,
    }


def tickets(start: str) -> list[Json]:
    epic: Json = {
        "id": "EAAAA",
        "title": "Proven Sprint",
        "labels": ["sprint:proven"],
        "body": f"Starting commit: {start}",
        "status": "open",
    }
    batches = [
        ticket(f"TCARD{n}", "cards", title=f"Day 1: cards ({level})")
        for n, level in enumerate(["Deep"] * 19 + ["Standard"] * 26 + ["Plain"] * 6)
    ]
    unfinished = [
        ticket("TRUN1", "cards", status="in_progress", landed_at=None),
        ticket("TRUN2", "cards", status="in_progress", landed_at=None),
        ticket("TFAIL", "cards", status="open", landed_at=None, claimed_at=LANDED),
    ]
    verdicts = (
        ["match"] * 21
        + ["exception"] * 2
        + ["no-equivalent"] * 3
        + ["evidence-missing"] * 9
    )
    builds: list[Json] = []
    mechanics = [*(FAMILY + QUIET), *(f"other{n}" for n in range(10))]
    for n, mechanic in enumerate(mechanics):
        note = [f"critic: {mechanic} round 1: 1 pass, 3 {'fail' if n < 6 else 'pass'}"]
        if n < 6:
            note.append(
                f"critic: {mechanic} round 2: 1 pass, 3 {'fail' if n < 2 else 'pass'}"
            )
        if n == 0:
            note += [
                f"parity: {mechanic} / moment {i}: {verdict} at abc1234"
                for i, verdict in enumerate(verdicts)
            ]
        builds.append(
            ticket(
                f"TBLD{n}", "build", assignee=f"cse_{n}", close_reason="\n".join(note)
            )
        )
    repairs = [
        ticket(f"TFIX{n}", "repair", created_by=f"cse_{n}", status="open")
        for n in range(2)
    ]
    steward = ticket("TSTEW", "steward", landed_at=None)
    return [epic, *batches, *unfinished, *builds, *repairs, steward]


class Store(sources.Store):
    """$1,020 spent by `claude-b`, $61 of it on no ticket, and `claude-c` read at 4:10 PM."""

    def __init__(self, claude_b: bool = True, refused: bool = True) -> None:
        super().__init__()
        self.claude_b = claude_b
        self.refused = refused

    def costs(
        self, since: datetime, until: datetime
    ) -> list[tuple[str, str, float]]:
        made_up = tickets("0" * 40)
        dollars = {"Deep": 6.9, "Standard": 4.6, "Plain": 2.5}
        out: list[tuple[str, str, float]] = []
        for found in made_up:
            if found["id"].startswith("TCARD"):
                level = found["title"].split("(")[1][:-1]
                out.append((found["id"], "claude-b", dollars[level]))
        for n, mechanic in enumerate(FAMILY + QUIET):
            cost = 17.2 if mechanic in FAMILY else 4.1
            out.append((f"TBLD{n}", "claude-b", cost))
        rest = 1020.0 - 61.0 - sum((cost for _, _, cost in out), 0.0)
        out += [("TSTEW", "claude-b", rest), ("TOTHER", "claude-b", 61)]
        return [
            (f"by-{ticket[1:].lower()}", account, cost)
            for ticket, account, cost in out
        ]

    def readings(self) -> dict[str, tuple[float, datetime, datetime]]:
        week = timedelta(days=7)
        old = NOW.replace(hour=16, minute=10)
        found = {
            "claude-c": (
                31.0,
                datetime.fromisoformat("2027-01-07T07:00:00-08:00"),
                old,
            )
        }
        if self.claude_b:
            # Of its week, 43 points of the 99 are behind.
            found["claude-b"] = (43.0, NOW + week * (1 - 43 / 99), NOW)
        return found

    def refusals(self, since: datetime, until: datetime) -> list[tuple[str, str]]:
        return [("by-card0", "failed-checks")] if self.refused else []


def gather(
    made_up: tuple[Path, str],
    repo: Path | None = None,
    every: list[Json] | None = None,
    store: Store | None = None,
) -> str:
    root, start = made_up
    root = repo or root
    lists = {
        1: tuple(CARDS[:600]),
        2: tuple(CARDS[600:1400]),
        3: tuple(CARDS[1400:]),
    }

    def level(name: str) -> str:
        return "Deep" if name < CARDS[REACHED + 75] else "Plain"

    given = sources.Sources(
        repo=root,
        sprint=root / "data" / "proven-sprint.json",
        tickets=lambda: tickets(start) if every is None else every,
        store=store or Store(),
        filed=lambda: plan.Filed(lists=lists),
        card_paths=lambda: {name: path_of(name) for name in CARDS},
        card_records=lambda names: {
            name: {
                "faces": [{"type_line": "Creature"}],
                "keywords": ["Morph"]
                if SETTLED <= int(name[1:]) < SETTLED + PENDING
                else [],
            }
            for name in names
        },
        levels=lambda: level,
    )
    return report.text(report.gather(given, None, NOW))


def test_the_numbers_of_the_plans_example(made_up: tuple[Path, str]) -> None:
    printed = gather(made_up)

    for expected in (
        "day 3 (Jan 5, 10:00 PM to Jan 6, 10:00 PM)",
        "NOT GREEN: 3 not measured",
        "reached 2,312 of 2,407 due, settled 1,498, pending interface 611, "
        "other open items 203",
        "batches: 51 landed, 2 running (not in the averages), 1 failed",
        "Deep $6.90 (plan $6.00, 19 batches)   Standard $4.60 (26)   Plain $2.50 (6)",
        "Signature not measured (0 reviewed)   Family $17.20 (4)   Quiet $4.10 (3)",
        "21 match, 2 exception, 3 no equivalent, 9 evidence missing, 0 mismatch",
        "first round: 11 of 17 builds without a fail. After the last: 15, "
        "and 2 repairs filed",
        "1,961 alike, 318 no pair possible, 7 differ (2 causes), 26 not measured",
        "claude-b 43% of its week used, line 43%, $1,020 spent, $61 of it on no ticket",
        "claude-c not measured: no reading since 4:10 PM",
        "work $12,940, money $14,280 less 10% = $12,850: OVER by $90 -> cut depth",
        "cut 1: depth of reading",
        "1,488 unconfirmed (-8), target for Jan 10 is 1,425: behind",
    ):
        assert expected in printed, printed


def test_a_day_without_landings_does_not_pass(made_up: tuple[Path, str]) -> None:
    every = [{**found, "landed_at": None} for found in tickets(made_up[1])]

    printed = gather(made_up, every=every, store=Store(refused=False))

    assert "NOT GREEN" in printed
    assert "landings refused: not measured" in printed
    assert "landings reverted: not measured" in printed
    assert "first round" not in printed


def test_a_missing_reading_gives_no_forecast(made_up: tuple[Path, str]) -> None:
    printed = gather(made_up, store=Store(claude_b=False))

    assert "NOT GREEN" in printed
    assert "claude-b not measured" in printed
    assert "forecast not measured" in printed


def test_a_missing_file_of_outcomes_is_not_a_settled_card(
    made_up: tuple[Path, str], tmp_path: Path
) -> None:
    root = tmp_path / "copy"
    shutil.copytree(made_up[0], root)
    shutil.rmtree(root / "data" / "proven")

    printed = gather(made_up, repo=root)

    assert "NOT GREEN" in printed
    assert "settled not measured" in printed
    assert "2,312 reached cards have no row of outcomes" in printed
    assert "Oracles     not measured" in printed


def test_an_open_review_and_a_build_repair_are_counted() -> None:
    epic = {"id": "ED", "title": "Proven Sprint, day 3: Acting on the card"}
    review = ticket("TR", "review", parent="ED", title="Review it", status="open")
    build = ticket("TB", "build", assignee="cse_b", close_reason="critic: a round 1:")
    repair = ticket("AV3M8", "repair", created_by="cse_b")

    left = measures.units({}, 0, [epic, review], set(), 0)
    done = measures.finished([build, repair], {"by-b": 16, "AV3M8": 10}, {"a": "quiet"})

    assert left["review"] == 1
    assert done == {"quiet": [26]}
