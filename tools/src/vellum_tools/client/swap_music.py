"""The music case of the swap check (`native-swap`): the menu music plays on across a real swap.

When the app updates itself, the old version of the library hands over where its music is and
is closed. Its music plays on until the new version plays the same track on from where it would
have got to, and stops it then (`audio::linger` in `vellum_client`). The case swaps from one real library to the other once the first one's music
plays (`--after-music`), with the music muted so that the run makes no noise. It reads the two
lines the libraries log: where the first stopped its music and where the second resumed it, each
with the wall clock. It fails when the second plays another track or variant, when it starts
more than `POSITION_TOLERANCE_MS` from the handed-over position plus the time since the
handoff, when the music is silent for longer than `SILENCE_LIMIT_MS`, or when a thread of the
first library still runs once the second's music plays.
"""

from __future__ import annotations

import json
import re
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from .swap_run import SwapCheckError, Target, run_host

# How far the resumed music may be from the handed-over position plus the time since.
POSITION_TOLERANCE_MS = 250
# The longest silence between the two versions' music that the case accepts: about the
# shortest gap a player hears. Without the old version's music playing on, a swap of release
# libraries left about 950 ms of silence on a MacBook Pro.
SILENCE_LIMIT_MS = 150

MUSIC_RE: re.Pattern[str] = re.compile(
    r"vellum: music (stopped|resumed): (\w+) variant (\d+) at (\d+) ms of (\d+) ms, "
    r"unix (\d+) ms"
)


@dataclass(frozen=True)
class Heard:
    """One `vellum: music ...` line: the music, its variant, how far into it, the variant's
    length, and the wall clock."""

    music: str
    variant: int
    at_ms: int
    length_ms: int
    unix_ms: int


@dataclass(frozen=True)
class MusicSwap:
    """What the case measured: the silence between the versions' music, and how far the
    resumed music was from where the old music would have got to."""

    silence_ms: int
    off_ms: int


def heard(output: str) -> dict[str, list[Heard]]:
    """The music lines of `output`, by what happened."""
    found: dict[str, list[Heard]] = {"stopped": [], "resumed": []}
    for match in MUSIC_RE.finditer(output):
        found[match.group(1)].append(
            Heard(
                music=match.group(2),
                variant=int(match.group(3)),
                at_ms=int(match.group(4)),
                length_ms=int(match.group(5)),
                unix_ms=int(match.group(6)),
            )
        )
    return found


def measure(output: str, handoff: dict[str, Any] | None) -> MusicSwap:
    """Checks the music across the swap in a run's `output`, given the first library's handoff
    from just before the swap, and returns the measurements."""
    music = (handoff or {}).get("music")
    if not isinstance(music, dict):
        raise SwapCheckError(
            f"music swap: the first library handed over no music: {handoff!r}\n{output}"
        )
    found = heard(output)
    if not found["stopped"] or not found["resumed"]:
        raise SwapCheckError(
            f"music swap: expected a music stopped and a music resumed line:\n{output}"
        )
    stopped = found["stopped"][0]
    resumed = found["resumed"][0]
    if (resumed.music, resumed.variant) != (stopped.music, stopped.variant):
        raise SwapCheckError(
            f"music swap: {stopped.music} variant {stopped.variant} stopped, "
            f"but {resumed.music} variant {resumed.variant} resumed"
        )
    since = resumed.unix_ms - int(music["written_unix_ms"])
    expected = (int(music["position_ms"]) + since) % max(resumed.length_ms, 1)
    # A looping track may have gone round between the handoff and the resume.
    off = abs(resumed.at_ms - expected)
    off = min(off, resumed.length_ms - off)
    silence = resumed.unix_ms - stopped.unix_ms
    print(
        f"music swap: {stopped.music} variant {stopped.variant} stopped at "
        f"{stopped.at_ms} ms and resumed at {resumed.at_ms} ms, {off} ms from where it "
        f"would have got to, after {silence} ms of silence",
        flush=True,
    )
    if off >= POSITION_TOLERANCE_MS:
        raise SwapCheckError(
            f"music swap: resumed at {resumed.at_ms} ms, {off} ms from the "
            f"{expected} ms it would have got to:\n{output}"
        )
    if silence > SILENCE_LIMIT_MS:
        raise SwapCheckError(
            f"music swap: the music was silent for {silence} ms between the versions, "
            f"more than {SILENCE_LIMIT_MS} ms:\n{output}"
        )
    return MusicSwap(silence_ms=silence, off_ms=off)


def write_muted_settings(data_dir: Path) -> None:
    """Writes a `settings.json` with every sound muted, so that the run plays to the device
    without being heard."""
    data_dir.mkdir(parents=True, exist_ok=True)
    settings = {"version": 2, "muted": True, "analytics_answered": True}
    (data_dir / "settings.json").write_text(
        json.dumps(settings) + "\n", encoding="utf-8"
    )


def check_music_swap(
    host: Path,
    install: Callable[[Path], None],
    home: Path,
    *,
    second: str,
    public_key_path: Path,
    target: Target,
) -> MusicSwap:
    """Swaps to the version `second` once the first library's music plays, after
    `install(data_dir)` has laid out both versions with the first as current, and measures the
    music across the swap."""
    data_dir = target.data_dir_for_home(home)
    write_muted_settings(data_dir)
    install(data_dir)
    result = run_host(
        host,
        home,
        [
            "--public-key",
            str(public_key_path),
            "--offscreen",
            "--for",
            "0",
            "--swap-to",
            second,
            "--after-frames",
            "1",
            "--after-music",
        ],
        target,
        label="music swap",
    )
    if result.returncode != 0:
        raise SwapCheckError(
            f"music swap exited with status {result.returncode}:\n{result.output}"
        )
    if result.build_info is None or result.build_info.get("commit") != second:
        raise SwapCheckError(
            f"music swap: expected build-info commit {second}, got "
            f"{result.build_info!r}:\n{result.output}"
        )
    if result.closed_threads_later != (0,):
        raise SwapCheckError(
            "music swap: expected no thread of the first library once the second's music "
            f"played, got {result.closed_threads_later!r}:\n{result.output}"
        )
    return measure(result.output, result.handoff_before)
