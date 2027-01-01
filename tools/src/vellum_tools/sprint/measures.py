"""The numbers of `just sprint report`, each a function of what it is given."""

from __future__ import annotations

import json
import math
import re
from collections import Counter
from collections.abc import Callable, Iterable, Mapping, Sequence
from typing import Any

from . import depth, forecast, outcomes, plan

Json = dict[str, Any]
CHANGED: tuple[str, ...] = ("engine/cards", "engine/crates/vellum_card", "client")
# The reasons for which a landing was turned down on its content. The others, such as a tip
# that moved, say nothing about the work.
REFUSALS: tuple[str, ...] = ("failed-checks", "broken-base", "conflict", "other")
REVERTED = "A tip round reverted this landing:"
VERDICTS: tuple[str, ...] = (
    "match",
    "exception",
    "no-equivalent",
    "evidence-missing",
    "mismatch",
)
CRITIC: re.Pattern[str] = re.compile(
    r"^[ \t`*-]*critic:[ \t]*(.+?)[ \t]+round[ \t]+(\d+):(.*)$", re.M
)
PARITY: re.Pattern[str] = re.compile(
    r"^[ \t`*-]*parity:[ \t]*(.+?)[ \t]*/[ \t]*(.+?):[ \t]*"
    rf"({'|'.join(VERDICTS)})[ \t]+at[ \t]+[0-9a-f]+",
    re.M,
)
SCORE: re.Pattern[str] = re.compile(r"\b([1-8]) (pass|note|fail)\b")
CLASS: re.Pattern[str] = re.compile(r"\bClass:\s+([a-z][a-z-]*)\.")


# Lines, bugs and words.


def lines_changed(numstat: str, deleted: str) -> dict[str, tuple[int, int]]:
    """Lines added and removed under each directory of `CHANGED`, from `git diff --numstat`,
    less the `// Provisional` lines that `deleted`, a `git diff -U0` of the cards, removes.
    """
    out = {directory: (0, 0) for directory in CHANGED}
    for line in numstat.splitlines():
        added, removed, path = line.split("\t", 2)
        for directory in CHANGED:
            if path.startswith(f"{directory}/") and added != "-":
                before = out[directory]
                out[directory] = (before[0] + int(added), before[1] + int(removed))
    provisional = sum(
        line.startswith("-// Provisional (") for line in deleted.splitlines()
    )
    added_cards, removed_cards = out["engine/cards"]
    out["engine/cards"] = (added_cards, removed_cards - provisional)
    return out


def bug_classes(diff: str) -> dict[str, int]:
    """The entries of each class that a `git diff -U0` of the bug history added. A rewrapped
    entry is removed and added again, so it counts for nothing."""
    sides = {
        sign: " ".join(
            line[1:].strip()
            for line in diff.splitlines()
            if line.startswith(sign) and not line.startswith(sign * 3)
        )
        for sign in "+-"
    }
    found = Counter(CLASS.findall(sides["+"]))
    found.subtract(CLASS.findall(sides["-"]))
    return {name: count for name, count in sorted(found.items()) if count > 0}


def prompt_words(text: str) -> Json:
    """The words of each prompt of `prompt-words.json`: a number, or an object with `words`,
    by the prompt's name."""
    counts: dict[str, int] = {
        name: int(value["words"] if isinstance(value, dict) else value)
        for name, value in json.loads(text).items()
    }
    longest = sorted(counts.items(), key=lambda item: (-item[1], item[0]))[:5]
    return {
        "prompts": len(counts),
        "words": sum(counts.values()),
        "mean": round(sum(counts.values()) / len(counts), 1) if counts else 0.0,
        "longest": dict(longest),
    }


# Tickets.


def sprint_tickets(tickets: Iterable[Json]) -> list[Json]:
    """The tickets of the sprint, from every ticket."""
    held: dict[str, Json] = {str(t["id"]): t for t in tickets}

    def ours(ticket: Json | None) -> bool:
        while ticket is not None:
            if any(str(x).startswith("sprint:") for x in ticket.get("labels") or ()):
                return True
            ticket = held.get(str(ticket.get("parent")))
        return False

    return [t for t in held.values() if ours(t)]


def kind(ticket: Json) -> str | None:
    """The ticket's kind, from its `sprint:` label. An epic has none."""
    for label in ticket.get("labels") or ():
        name = str(label).removeprefix("sprint:")
        if name != str(label) and name != "proven":
            return name
    return None


def stored_ids(ticket: str) -> tuple[str, str]:
    """How the efficiency store may spell a ticket's ID: `EJM5C.7` is `by-jm5c.7`, and a
    ticket that the hub filed, such as `AV3M8`, keeps its ID."""
    bare = ticket[1:] if ticket[:1] in ("T", "E", "M") else ticket
    return f"by-{bare.lower()}", ticket


def notes(ticket: Json) -> list[str]:
    """The landing note and the comments."""
    return [
        ticket.get("close_reason") or "",
        *(c["text"] for c in ticket.get("comments") or ()),
    ]


def reverted(tickets: Iterable[Json], holds: Callable[[str | None], bool]) -> list[str]:
    """The tickets whose landing was reverted in the period, once for each revert."""
    return sorted(
        str(ticket["id"])
        for ticket in tickets
        for comment in ticket.get("comments") or ()
        if REVERTED in comment["text"] and holds(comment["at"])
    )


def refused(rows: Iterable[tuple[str, str]], tickets: Iterable[Json]) -> dict[str, int]:
    """The sprint's refused landings by reason, from each refusal's ticket and reason."""
    ours = {held for t in tickets for held in stored_ids(str(t["id"]))}
    found = Counter(
        reason for ticket, reason in rows if ticket in ours and reason in REFUSALS
    )
    return dict(sorted(found.items()))


def batches(tickets: Iterable[Json]) -> dict[str, int]:
    """The card batches that landed, run now, or were tried and did not land."""
    out = {"landed": 0, "running": 0, "failed": 0}
    for ticket in tickets:
        if kind(ticket) != "cards":
            continue
        if ticket.get("landed_at"):
            out["landed"] += 1
        elif ticket.get("status") == "in_progress":
            out["running"] += 1
        elif ticket.get("status") == "closed" or ticket.get("claimed_at"):
            out["failed"] += 1
    return out


def critic_lines(tickets: Iterable[Json]) -> list[Json]:
    """The `critic:` lines of the landed builds, one for each mechanic and round."""
    found: dict[tuple[str, str, int], Json] = {}
    for ticket in tickets:
        if kind(ticket) != "build" or not ticket.get("landed_at"):
            continue
        for text in notes(ticket):
            for mechanic, number, rest in CRITIC.findall(text):
                key = (str(ticket["id"]), mechanic.lower(), int(number))
                found[key] = {
                    "build": key[0],
                    "mechanic": key[1],
                    "round": key[2],
                    "scores": {q: score for q, score in SCORE.findall(rest)},
                }
    return [found[key] for key in sorted(found)]


def critic(tickets: Sequence[Json]) -> Json | None:
    """How many builds the critic passed in the first round and after the last, the repairs
    those builds filed, and how often each question got each score."""
    lines = critic_lines(tickets)
    if not lines:
        return None
    first: dict[tuple[str, str], Json] = {}
    last: dict[tuple[str, str], Json] = {}
    for line in lines:
        key = (line["build"], line["mechanic"])
        first.setdefault(key, line)
        last[key] = line

    def passed(found: Mapping[tuple[str, str], Json]) -> int:
        failed = {
            build
            for (build, _), line in found.items()
            if "fail" in line["scores"].values()
        }
        return len({build for build, _ in found} - failed)

    builds = {line["build"] for line in lines}
    sessions = {t.get("assignee") for t in tickets if str(t["id"]) in builds} - {None}
    questions = {str(q): {"pass": 0, "note": 0, "fail": 0} for q in range(1, 9)}
    for line in lines:
        for question, score in line["scores"].items():
            questions[question][score] += 1
    return {
        "builds": len(builds),
        "first": passed(first),
        "last": passed(last),
        "repairs": sum(
            kind(t) == "repair" and t.get("created_by") in sessions for t in tickets
        ),
        "questions": questions,
    }


def verdicts(
    records: Mapping[str, Mapping[str, object]], tickets: Iterable[Json]
) -> dict[str, int] | None:
    """The interactions by verdict, from the mechanic records and then from the `parity:`
    lines of the builds, the later of which wins."""
    found: dict[tuple[str, str], str] = {}
    for record in records.values():
        interactions: Any = record.get("interactions") or []
        for one in interactions:
            found[str(record["name"]).lower(), str(one["name"]).lower()] = str(
                one["verdict"]
            )
    landed = [t for t in tickets if t.get("landed_at")]
    for ticket in sorted(landed, key=lambda t: str(t["landed_at"])):
        for text in notes(ticket):
            for mechanic, interaction, verdict in PARITY.findall(text):
                found[mechanic.lower(), interaction.lower()] = verdict
    if not found:
        return None
    count = Counter(found.values())
    return {verdict: count[verdict] for verdict in VERDICTS}


# Cards.

# Whether each fact of a row, in the order of its columns, is good.
GOOD: tuple[Callable[[str], bool], ...] = (
    lambda scenarios: scenarios == "enough",
    lambda rulings: rulings == "all",
    lambda oracle: oracle == "confirmed",
    lambda pairs: pairs.startswith("alike ") or pairs == "none possible",
)


def cards(
    due: Iterable[str],
    paths: Mapping[str, str],
    start: set[str],
    left: set[str],
    rows: Mapping[str, outcomes.Row],
    interface: Callable[[str], str],
) -> Json:
    """How far the cards due are. Those are the cards of `due` that had a line at the
    starting commit, whose files are `start`. `left` are the files that still have one.
    """
    out: Json = {
        "due": 0,
        "reached": 0,
        "settled": 0,
        "pending": 0,
        "open": 0,
        "unrecorded": 0,
        "withdrawn": 0,
        "open_by_kind": {},
    }
    by_kind: Counter[str] = Counter()
    for name in due:
        path = paths.get(name)
        if path is None:
            out["withdrawn"] += 1
            continue
        if path not in start:
            continue
        out["due"] += 1
        if path in left:
            continue
        out["reached"] += 1
        row = rows.get(name)
        if row is None:
            out["unrecorded"] += 1
            continue
        state = interface(name)
        if outcomes.settled(row, state):
            out["settled"] += 1
            continue
        out["pending" if state.startswith("pending") else "open"] += 1
        by_kind.update(
            column
            for column, bad in (
                ("scenarios", row.scenarios.startswith("misses")),
                ("rulings", row.rulings.endswith("missing")),
                ("oracle", row.oracle in ("partly", "none")),
                ("pairs", row.pairs in ("differs", "failed")),
                (
                    "unmeasured",
                    outcomes.UNMEASURED
                    in (row.scenarios, row.rulings, row.oracle, row.pairs),
                ),
            )
            if bad
        )
        facts = (row.scenarios, row.rulings, row.oracle, row.pairs)
        if (
            state != "pending"
            and row.open
            and all(good(fact) for good, fact in zip(GOOD, facts))
        ):
            by_kind["ui or set check"] += 1
    out["open_by_kind"] = dict(sorted(by_kind.items()))
    return out


def pairs(rows: Iterable[outcomes.Row]) -> Json | None:
    """The cards by the result of their paired games, and the tickets behind the
    differences."""
    out: Counter[str] = Counter()
    causes: set[str] = set()
    for row in rows:
        out["alike" if row.pairs.startswith("alike ") else row.pairs] += 1
        if row.pairs == "differs":
            causes.update(row.open)
    if not out:
        return None
    return {**out, "causes": len(causes)}


# Units of work.


def finished(
    tickets: Iterable[Json],
    cost: Mapping[str, float],
    record_levels: Mapping[str, str],
) -> dict[str, list[float]]:
    """The dollars of each finished unit by kind: a batch or a record that landed, or a
    closed ticket of the other kinds. `cost` is each ticket's dollars by its stored ID, and
    `record_levels` the level of each mechanic with a record. A build's dollars are shared
    among the records it landed, with those of the repairs it filed. A unit with no dollars is left out.
    """

    def spent(ticket: Json) -> float:
        return sum(cost.get(held, 0.0) for held in stored_ids(str(ticket["id"])))

    tickets = list(tickets)
    # A build's repairs of the interface are those its session filed.
    repairs: dict[str, float] = {}
    for ticket in tickets:
        if kind(ticket) == "repair" and (session := ticket.get("created_by")):
            repairs[str(session)] = repairs.get(str(session), 0.0) + spent(ticket)
    out: dict[str, list[float]] = {}
    for ticket in tickets:
        found = kind(ticket)
        dollars = spent(ticket)
        if not dollars or ticket.get("status") != "closed":
            continue
        if found in ("design", "review", "vocabulary", "guard"):
            out.setdefault(found, []).append(dollars)
        elif not ticket.get("landed_at"):
            continue
        elif found == "cards":
            title = str(ticket.get("title"))
            for level in depth.LEVELS:
                if f"({level})" in title:
                    out.setdefault(level, []).append(dollars)
        elif found == "build":
            mechanics = {line["mechanic"] for line in critic_lines([ticket])}
            dollars += repairs.get(str(ticket.get("assignee")), 0.0)
            for mechanic in mechanics:
                if level := record_levels.get(mechanic):
                    out.setdefault(level, []).append(dollars / len(mechanics))
    return out


def records_left(missing: Iterable[str]) -> int:
    """The records still to make for these mechanics: the landwalks share one, and so do
    the kinds of cycling."""
    return len(
        {
            (
                "landwalk"
                if name.endswith("walk")
                else (
                    "typecycling"
                    if name.endswith("cycling") and name != "cycling"
                    else name
                )
            )
            for name in missing
        }
    )


def batches_left(
    names: Iterable[str], level: Callable[[str], str], sizes: Mapping[str, int]
) -> dict[str, int]:
    """The batches that these cards still need, at each level."""
    count = Counter(level(name) for name in names)
    return {found: math.ceil(n / sizes[found]) for found, n in count.items()}


def units(
    batches: Mapping[str, int],
    records: int,
    tickets: Iterable[Json],
    missing_days: set[int],
    days_left: float,
) -> dict[str, float]:
    """Every unit of work left, each once. The design and the review of a family that
    still lacks a record are in the price of its records."""
    tickets = list(tickets)
    # The number of each day's epic, which its tickets are under.
    days = {
        str(t["id"]): int(found[1])
        for t in tickets
        if (found := plan.DAY_TITLE.match(str(t.get("title"))))
    }
    out: dict[str, float] = {
        **batches,
        forecast.RECORD: records,
        "oracle": days_left,
        "repair": days_left,
        "other": days_left,
    }
    for ticket in tickets:
        found = kind(ticket)
        if ticket.get("status") == "closed":
            continue
        if found in ("vocabulary", "guard"):
            out[found] = out.get(found, 0) + 1
        elif found in ("design", "review"):
            day = days.get(str(ticket.get("parent")))
            if day is not None and day not in missing_days:
                out[found] = out.get(found, 0) + 1
    return out
