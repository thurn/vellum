"""`just sprint evidence <mechanic>`: everything already known about a mechanic in Arena, on
one page.

It prints the `arena-<mechanic>` sections of the closed set epics, the entries of
`data/ui-conventions.json` that name the mechanic, and the recordings in which a card with it
is cast or has an ability on the stack. Beside each recording it says whether it can be filmed.

The epics are kept in the cache for a day. The recordings' indexes are on the fleet's Macs, so
in a cloud session `vl video mechanic` runs on one of them.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import time
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from dataclasses import asdict, dataclass
from pathlib import Path
from typing import Any, cast

from .. import bugs, paths, video, video_cards, video_cloud

Json = dict[str, Any]
Run = Callable[..., Any]

CONVENTIONS: Path = paths.REPO / "data" / "ui-conventions.json"
DAY: float = 24 * 3600.0
# A cloud session may make 120 requests a minute of the hub, and there are about 270 epics.
PATIENCE: float = 600.0
PAUSE: float = 10.0
# Moments and times listed before the rest are only counted.
MOMENTS = 6
TIMES = 4
# A YouTube id, which is how recordings are named. A word such as `EnterAsCopy` is not one.
ID: re.Pattern[str] = re.compile(
    r"(?<![A-Za-z0-9_-])[A-Za-z0-9_-]{11}(?![A-Za-z0-9_-])"
)
WORDS: re.Pattern[str] = re.compile(r"(?:[A-Z][a-z]+)+")
TITLE: re.Pattern[str] = re.compile(r"\b(proven|playable)\b", re.I)
LEAD = (
    "All of this is a lead, not proof. A moment counts only when somebody looked at it."
)


@dataclass(frozen=True)
class Section:
    epic: str
    title: str
    text: str


def naming(mechanic: str) -> re.Pattern[str]:
    """Text that names the mechanic, whether its words are joined by spaces or hyphens."""
    words = r"[\s-]+".join(re.escape(word) for word in mechanic.lower().split())
    return re.compile(rf"(?<![a-z]){words}(?:s|d|ed|ing)?(?![a-z])", re.I)


def recordings_in(text: str) -> list[str]:
    """The recording ids that a text names, each once, in order."""
    found = (
        word.strip("-")
        for word in ID.findall(text)
        if not WORDS.fullmatch(word)
        and any(c.isupper() for c in word)
        and (any(c.isdigit() for c in word) or sum(c.isupper() for c in word[1:]) >= 2)
    )
    return list(dict.fromkeys(found))


def ask(run: Run, *args: str) -> Any:
    """`ignite ticket ...`, again after a pause while the hub refuses for too many requests."""
    until = time.monotonic() + PATIENCE
    while True:
        try:
            answer = run(*args)
            if isinstance(answer, dict) and "error" in answer:
                raise bugs.TicketError(str(cast(Json, answer)["error"]))
            return answer
        except bugs.TicketError as error:
            busy = "429" in str(error) or "too many requests" in str(error)
            if not busy or time.monotonic() > until:
                raise
            time.sleep(PAUSE)


def read_sections(run: Run) -> list[Section]:
    """The `arena-*` sections of every closed set epic, the Proven epics' first."""
    listed = ask(run, "list", "--label", "set-epic", "--all", "--limit", "5000")
    epics = sorted(
        (
            t
            for t in listed
            if t["type"] == "epic"
            and t["status"] == "closed"
            and TITLE.search(t["title"])
        ),
        key=lambda t: ("proven" not in t["title"].lower(), t["title"]),
    )
    print(f"reading {len(epics)} closed epics, a few minutes", file=sys.stderr)
    with ThreadPoolExecutor(max_workers=4) as pool:
        shown = list(pool.map(lambda t: ask(run, "show", t["id"]), epics))
    return [
        Section(epic["id"], epic["title"], part.strip())
        for epic, ticket in zip(epics, shown)
        for part in re.split(r"(?m)^(?=## )", ticket.get("design") or "")
        if part.startswith("## arena-")
    ]


def sections(run: Run) -> list[Section]:
    """`read_sections`, kept for a day."""
    kept = paths.cache_root() / "sprint" / "arena-sections.json"
    if kept.is_file() and time.time() - kept.stat().st_mtime < DAY:
        return [Section(**s) for s in json.loads(kept.read_text(encoding="utf-8"))]
    found = read_sections(run)
    kept.parent.mkdir(parents=True, exist_ok=True)
    part = kept.with_suffix(".part")
    part.write_text(json.dumps([asdict(s) for s in found]), encoding="utf-8")
    part.replace(kept)
    return found


def moments(entry: Json) -> list[tuple[str, str]]:
    """The recording and time of each moment an entry of the UI Conventions cites."""
    arena = cast(Json, entry.get("arena", {}))
    found = [
        (str(m["recording"]), str(m.get("time", "")))
        for m in cast(list[Json], arena.get("evidence", []))
    ]
    text = f"{entry.get('rule', '')} {arena.get('does', '')}"
    for name in recordings_in(text):
        times = re.findall(rf"{re.escape(name)}`?\s+`?(\d+(?::\d\d)+(?:\.\d+)?)", text)
        found += [(name, at) for at in times or [""] if (name, at) not in found]
    return found


def entries(mechanic: str, path: Path) -> list[Json]:
    """The entries of the UI Conventions that name the mechanic."""
    named = naming(mechanic)
    return [
        entry
        for entry in cast(list[Json], json.loads(path.read_text("utf-8"))["entries"])
        if named.search(
            " ".join(
                (
                    str(entry.get("name", "")),
                    str(entry.get("rule", "")),
                    str(cast(Json, entry.get("arena", {})).get("does", "")),
                )
            )
        )
    ]


def indexed(mechanic: str) -> Json:
    """`video_cards.mechanic_report`, from a fleet machine in a cloud session."""
    if not video_cloud.cloud_session():
        return video_cards.mechanic_report(mechanic)
    done = subprocess.run(
        ["ignite", "delegate", "video", "mechanic", mechanic],
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=False,
    )
    lines = [line for line in done.stdout.splitlines() if line.startswith("{")]
    if done.returncode or not lines:
        raise video.VideoError((done.stderr or done.stdout).strip()[-500:])
    return cast(Json, json.loads(lines[-1]))


def status(name: str, report: Json | None) -> str:
    if report is None:
        return "not checked"
    if name in report["retired"]:
        return "retired: only text and stills are left"
    if name in report["held"]:
        return "can be filmed"
    if name in report["unindexed"]:
        return "not in any list, though a video is here that was never indexed"
    return "not in any list"


def section_lines(found: list[Section], report: Json | None) -> list[str]:
    lines = [
        f"Sections of closed epics ({len(found)}); read one with `ignite ticket show`"
    ]
    for section in found:
        heading = section.text.splitlines()[0].removeprefix("## ")
        lines.append(f"  {section.epic}  {section.title}: {heading}")
        named = [f"{n} [{status(n, report)}]" for n in recordings_in(section.text)]
        if named:
            lines.append(f"    {', '.join(named)}")
    return lines


def entry_lines(found: list[Json], report: Json | None) -> list[str]:
    lines = [f"\nEntries of data/ui-conventions.json ({len(found)})"]
    for entry in found:
        lines.append(f'  {entry["kind"]}: "{entry.get("name", "")}"')
        cited = moments(entry)
        shown = [
            f"{f'{name} {at}'.strip()} [{status(name, report)}]"
            for name, at in cited[:MOMENTS]
        ]
        if len(cited) > MOMENTS:
            shown.append(f"{len(cited) - MOMENTS} more")
        if shown:
            lines.append(f"    {', '.join(shown)}")
    return lines


def cast_lines(report: Json) -> list[str]:
    casts = cast(dict[str, dict[str, list[str]]], report["casts"])
    lines = [f"\nRecordings with a card that has it on the stack ({len(casts)})"]
    for name, cards in casts.items():
        parts: list[str] = []
        for card, times in cards.items():
            more = f" and {len(times) - TIMES} more" if len(times) > TIMES else ""
            parts.append(f"{card} {', '.join(times[:TIMES])}{more}")
        lines.append(f"  {name} [{status(name, report)}]  {'; '.join(parts)}")
    return lines


def run(args: argparse.Namespace) -> int:
    mechanic = " ".join(str(args.mechanic).lower().split())
    named = naming(mechanic)
    try:
        found = [s for s in sections(bugs.ignite_ticket) if named.search(s.text)]
    except bugs.TicketError as error:
        print(error, file=sys.stderr)
        return 1
    report: Json | None = None
    try:
        report = indexed(mechanic)
    except (video.VideoError, OSError) as error:
        print(f"the recordings could not be searched: {error}", file=sys.stderr)
    lines = [mechanic, ""]
    lines += section_lines(found, report)
    lines += entry_lines(entries(mechanic, CONVENTIONS), report)
    lines += cast_lines(report) if report is not None else []
    print("\n".join([*lines, "", LEAD]))
    return 0 if report is not None else 1


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    parser = commands.add_parser(
        "evidence", help="what is already known about a mechanic in Arena"
    )
    parser.add_argument(
        "mechanic", help='such as foretell, or "venture into the dungeon"'
    )
    parser.set_defaults(func=run)
