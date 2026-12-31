"""The ticket store that the count trend files into, over the `ignite ticket` commands."""

from __future__ import annotations

import json
import os
import subprocess
import tempfile
from pathlib import Path
from typing import Any

# The ticket client. `IGNITE_BIN` names it when it is not on the path.
IGNITE_ENV = "IGNITE_BIN"


# The path of the ticket client.
def ignite_command() -> str:
    return os.environ.get(IGNITE_ENV, "ignite")


class IgniteTickets:
    """The ticket store of `count_trend`, over the `ignite ticket` commands."""

    def call(self, *args: str) -> tuple[int, str]:
        try:
            done = subprocess.run(
                [ignite_command(), "ticket", *args],
                stdin=subprocess.DEVNULL,
                capture_output=True,
                text=True,
                check=False,
            )
        except OSError as error:
            return 127, str(error)
        return done.returncode, done.stdout

    def json_reply(self, *args: str) -> Any:
        code, out = self.call(*args, "--json")
        if code != 0:
            return None
        try:
            return json.loads(out)
        except ValueError:
            return None

    def list_issues(self, *filters: str, include_closed: bool = False) -> object:
        extra = ["--all"] if include_closed else []
        found = self.json_reply("list", *filters, *extra)
        if isinstance(found, dict):
            found = found.get("tickets", found.get("results", []))
        return found if found is not None else []

    def add_comment(self, issue: str, comment: str) -> tuple[int, str]:
        return self.call("comment", issue, "--", comment)

    def create_issue(
        self, *, title: str, body: str, priority: str, labels: str
    ) -> tuple[int, str]:
        with tempfile.TemporaryDirectory() as scratch:
            body_file = Path(scratch) / "body.txt"
            body_file.write_text(body)
            return self.call(
                "create",
                title,
                "-p",
                f"P{priority}",
                "--labels",
                labels,
                "--body-file",
                str(body_file),
                # Filed by a check, so it stays on the machine that measured it.
                "--automatic",
            )

    def batch(self, request: dict[str, object]) -> Any:
        with tempfile.TemporaryDirectory() as scratch:
            batch_file = Path(scratch) / "batch.json"
            batch_file.write_text(json.dumps(request))
            return self.json_reply("batch", str(batch_file))

    def inspect_issues(
        self, *issues: str
    ) -> tuple[int, list[dict[str, object]]] | None:
        # An empty batch reads the hub sequence without changing any tickets.
        before = self.batch({"ops": []})
        if not isinstance(before, dict) or not isinstance(before.get("seq"), int):
            return None
        found = self.json_reply("show", *issues, "--comments", "--history")
        details = found if isinstance(found, list) else [found]
        return before["seq"], [ticket for ticket in details if isinstance(ticket, dict)]

    def close_issues(self, sequence: int, reasons: dict[str, str]) -> bool:
        # A comment advances the hub sequence but leaves the ticket version alone.
        result = self.batch(
            {
                "if": [{"seq": sequence}],
                "ops": [
                    {"op": "close", "id": issue, "reason": reason}
                    for issue, reason in reasons.items()
                ],
            }
        )
        return isinstance(result, dict) and isinstance(result.get("results"), list)
