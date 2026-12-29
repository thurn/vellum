"""Schedule a checked policy change for an outside module with a pending regression."""

from __future__ import annotations

import json
import re
import subprocess
import tempfile
from collections.abc import Callable
from datetime import datetime, timedelta
from pathlib import Path
from typing import Any
from urllib.parse import quote
from urllib.request import urlopen

from . import manifest, policy

FAMILY = "module-outside"
REPAIR_WINDOW = timedelta(days=14)
Read = Callable[[str], dict[str, Any]]


def check_name(module_id: str) -> str:
    return f"{FAMILY}:{module_id}"


def module_id(check: str) -> str:
    family, _, name = check.partition(":")
    if family != FAMILY:
        raise ValueError(f"unknown check {check}")
    return manifest.validate_id(name, Path("modules"))


def opened_at(ticket: dict[str, Any], check: str) -> datetime:
    """Use the latest opening or assignment of this check, including on a grouped ticket."""
    dates = [datetime.fromisoformat(ticket["created_at"])]
    for event in ticket["history"]:
        change = event["change"]
        if isinstance(change, dict) and change.get("status") == ["closed", "open"]:
            dates.append(datetime.fromisoformat(event["at"]))
    added = f"Another check fails: {check}. Ignite groups failing checks "
    moved = re.compile(
        rf"^[^\n]* moved the failing check {re.escape(check)} here from "
    )
    for comment in ticket["comments"]:
        message = comment["text"]
        if message.startswith(added) or moved.match(message):
            dates.append(datetime.fromisoformat(comment["at"]))
    return max(dates)


def pending_changes(
    switchable: set[str],
    now: datetime,
    read: Read,
) -> list[dict[str, object]]:
    """Only the hub's active regressions can age into policy changes."""
    changes: list[dict[str, object]] = []
    if not switchable:
        return changes
    wanted = {check_name(name): name for name in switchable}
    for row in read("/regressions/open")["regressions"]:
        check = row["check"]
        if check not in wanted or row.get("retiring"):
            continue
        regression = row["ticket"]
        ticket = read(f"/tickets/{quote(regression, safe='')}?history=1&comments=1")
        if ticket["status"] == "closed":
            continue
        opened = opened_at(ticket, check)
        if now - opened < REPAIR_WINDOW:
            continue
        changes.append(
            switch_off_ticket(wanted[check], regression, opened, ticket["version"])
        )
    return changes


def switch_off_ticket(
    name: str, regression: str, opened: datetime, version: int
) -> dict[str, object]:
    check = check_name(name)
    return {
        "if": [{"id": regression, "version": version}],
        "ops": [
            {
                "op": "create",
                "request_key": f"module-switch-off:{name}:{regression}:{opened.isoformat()}",
                "deps": [{"on": regression, "kind": "discovered-from"}],
                "fields": {
                    "title": f"Switch off outside module {name}",
                    "type": "task",
                    "status": "open",
                    "priority": 2,
                    "labels": ["tier:light"],
                    "estimate_minutes": 10,
                    "body": (
                        f"The tip verification regression {regression} for {check} "
                        "has been pending for at least 14 days.\n\n"
                        f"Run `ignite test {check}` at your current base. If the check "
                        "passes or the repair is already on staging, close this ticket. "
                        "If the test still fails, run "
                        f"`just module switch-off {name}`, commit the policy change and "
                        "run `ignite land`. If verification is incomplete, report the "
                        "blocker and release the ticket. Preserve the module and its saves."
                    ),
                    "acceptance": (
                        f"Add {name} to switched_off in data/modules.json through the "
                        "normal core landing gate."
                    ),
                },
            }
        ],
    }


def hub_reader(root: Path) -> Read:
    hub = manifest.table(root / "ignite.toml")["hub"]
    base: str = f"{hub['url'].rstrip('/')}/{hub['project']}/api"

    def read(route: str) -> dict[str, Any]:
        with urlopen(base + route, timeout=20) as response:
            data = json.load(response)
        if not isinstance(data, dict):
            raise ValueError(f"Ignite did not return an object for {route}")
        return data

    return read


def schedule(root: Path, now: datetime) -> None:
    modules = manifest.discover(root / "modules")
    entries = policy.read(root, modules)
    eligible = policy.switchable(modules, entries) - set(entries["switched_off"])
    for batch in pending_changes(eligible, now, hub_reader(root)):
        with tempfile.TemporaryDirectory() as temporary:
            request = Path(temporary) / "module-switch-off.json"
            request.write_text(json.dumps(batch), encoding="utf-8")
            subprocess.run(
                ["ignite", "ticket", "batch", str(request)], cwd=root, check=True
            )
