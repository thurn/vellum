"""Case 1a of the swap check (`swap_check`): a clean quit before the trial ends.

The host keeps a swapped-to version on trial, written as `pending` in `update/current.json`,
until it has drawn for ten seconds, and the next launch marks a version still `pending` bad, as
a crash. A player who quits soon after an update must not lose it that way: the clean exit
clears `pending`. Before it did, the installed app on macOS marked two good builds bad after the
player quit with Cmd+Q, and the updater refused them for good.
"""

from __future__ import annotations

import json
from pathlib import Path

from .swap_run import SwapCheckError, Target, run_host


def check_clean_quit_on_trial(
    host: Path,
    home: Path,
    public_key_path: Path,
    target: Target,
    *,
    second: str,
    run_ms: int,
) -> None:
    """Follows a swap run under `home` that swapped to `second` and ended cleanly before the
    trial did: verifies that `pending` is clear, then relaunches for `run_ms` and verifies that
    `second` is not marked bad."""
    current = target.data_dir_for_home(home) / "update" / "current.json"
    after_quit = json.loads(current.read_text(encoding="utf-8"))
    if after_quit.get("pending") is not None:
        raise SwapCheckError(
            f"clean quit on trial: expected the clean exit to clear pending, got {after_quit!r}"
        )
    relaunch = run_host(
        host,
        home,
        ["--public-key", str(public_key_path), "--offscreen", "--for", str(run_ms)],
        target,
        label="clean quit on trial relaunch",
    )
    if relaunch.returncode != 0:
        raise SwapCheckError(
            f"clean quit on trial: the relaunch exited with status "
            f"{relaunch.returncode}:\n{relaunch.output}"
        )
    after_relaunch = json.loads(current.read_text(encoding="utf-8"))
    if second in after_relaunch.get("bad", []):
        raise SwapCheckError(
            f"clean quit on trial: the relaunch marked {second} bad after a clean exit:\n"
            f"{after_relaunch!r}\n{relaunch.output}"
        )
