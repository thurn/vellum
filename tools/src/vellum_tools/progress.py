"""Progress lines for `ignite run`.

`ignite run --hang-limit` counts a command as stuck when the file that `IGNITE_PROGRESS_FILE`
names gains no line for 30 minutes, and shows the last line as the command's step in
`ignite status` and in the stuck message. A long command calls `say` whenever it starts a
new part of its work. Run by hand, with the variable unset, `say` does nothing.
"""

from __future__ import annotations

import os
from pathlib import Path

ENV = "IGNITE_PROGRESS_FILE"


def say(line: str) -> None:
    """Appends `line` to the progress file when `IGNITE_PROGRESS_FILE` is set."""
    target = os.environ.get(ENV)
    if target:
        with Path(target).open("a", encoding="utf-8") as out:
            out.write(f"{line}\n")
