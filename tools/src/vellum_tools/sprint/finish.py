"""`just sprint plan --finish`: what is open after day 31 leaves the sprint.

The open tickets move to a standalone epic with the label `proven-bug`, where the other
accounts work them. A batch can't move a ticket into an epic that the same batch creates, so
the first run writes only the epic, and the run after it writes the moves.
"""

from __future__ import annotations

from collections.abc import Callable, Iterator
from typing import Any

# A ticket as `ignite ticket` prints it, or an operation of a batch file.
Json = dict[str, Any]

TITLE = "What the Proven Sprint left open"
LABEL = "proven-bug"
# The sprint's own machinery, which stays and is closed by its last run.
STAYS: tuple[str, ...] = ("sprint:close", "sprint:steward")
# The labels that mean something only inside the sprint.
DROPPED: tuple[str, ...] = (
    "sprint:",
    "design:",
    "no-provider:",
    "provider:claude-b",
    "provider:claude-c",
    "machine:cloud",
)


def below(parent: str, run: Callable[..., Any]) -> Iterator[Json]:
    """Every ticket under `parent`, at any depth, but for the epics."""
    for ticket in run("list", "--parent", parent, "--all"):
        if ticket["type"] == "epic":
            yield from below(ticket["id"], run)
        else:
            yield ticket


def operations(sprint: str, run: Callable[..., Any]) -> tuple[list[Json], str]:
    """The batch's operations, and what to tell whoever runs it."""
    standing = [
        ticket["id"]
        for ticket in run("list", "--label", LABEL, "--all")
        if ticket["type"] == "epic"
        and ticket["title"] == TITLE
        and ticket["status"] != "closed"
    ]
    if not standing:
        fields: Json = {
            "title": TITLE,
            "type": "epic",
            "status": "open",
            "priority": 2,
            "body": "What was open after day 31 of the Proven Sprint. The plan is "
            "`docs/proven-sprint.md`.",
            "acceptance": "Its tickets are done.",
            "labels": [LABEL],
        }
        return [{"op": "create", "fields": fields}], (
            "This files the epic. Then run --finish again to move the open tickets."
        )
    moving: list[Json] = []
    worked: list[str] = []
    for ticket in below(sprint, run):
        if ticket["status"] == "closed" or set(STAYS) & set(ticket["labels"]):
            continue
        if ticket["status"] == "in_progress" or ticket.get("assignee"):
            worked.append(ticket["id"])
        else:
            moving.append(ticket)
    ids = {ticket["id"] for ticket in moving}
    # The hub checks after each move that no wait joins two epics. So every wait of a ticket
    # that moves is removed first, and those between two that move are added back after.
    waits: dict[tuple[str, str], str] = {}
    for ticket in moving:
        for edge in run("show", ticket["id"]).get("edges", []):
            if "blocks" in edge["kind"]:
                waits[edge["src"], edge["dst"]] = edge["kind"]
    ops: list[Json] = [
        {"op": "dep_remove", "id": src, "on": dst, "kind": kind}
        for (src, dst), kind in waits.items()
    ]
    ops += [
        {
            "op": "update",
            "id": ticket["id"],
            "set": {"parent": standing[0]},
            "add_labels": [LABEL],
            "remove_labels": [
                label for label in ticket["labels"] if label.startswith(DROPPED)
            ],
        }
        for ticket in moving
    ]
    # A ticket's old ID stays its alias, so these name the moved tickets.
    ops += [
        {"op": "dep_add", "id": src, "on": dst, "kind": kind}
        for (src, dst), kind in waits.items()
        if src in ids and dst in ids
    ]
    told = f"{len(moving)} tickets move to {standing[0]}."
    if worked:
        told += f" Run --finish again once these are free: {', '.join(worked)}."
    return ops, told
