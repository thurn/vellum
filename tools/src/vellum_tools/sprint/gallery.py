"""`just sprint gallery [--since <date>] --out <folder>`: the page the owner looks at each
Sunday, one HTML file that needs nothing else.

It takes each mechanic whose record (`data/client/mechanics/`) was added or changed since the
date, signature mechanics first and, among equals, the one that changed first. Each recording of a
record's `shown` is filmed on a desktop and on a phone, from the seat `you`, now and in a
second worktree at the last commit before the date. After the films come the sprint report's
numbers, the critic's failures and the design tickets' `arena-idea:` lines.
"""

from __future__ import annotations

import argparse
import base64
import functools
import html
import json
import re
import subprocess
import sys
import tempfile
from collections.abc import Callable, Iterable, Iterator
from contextlib import contextmanager
from dataclasses import dataclass, replace
from datetime import date, datetime, time, timedelta
from pathlib import Path
from typing import cast
from zoneinfo import ZoneInfo

from .. import paths
from . import measures, report
from .sources import Json, Missing, Sources, read_tickets

Json = dict[str, object]

PACIFIC: ZoneInfo = ZoneInfo("America/Los_Angeles")
RECORDS = "data/client/mechanics"
LEVELS: tuple[str, ...] = ("signature", "family", "quiet")
# Each layout and the width its frames are scaled down to.
LAYOUTS: dict[str, int] = {"desktop": 760, "phone": 390}
RATE = 15
# The most frames `just client film` draws in one picture.
MOST_FRAMES = 24
# The page stays under 60 MB.
LIMIT = 60_000_000
IDEA: re.Pattern[str] = re.compile(r"arena-idea:\s*(.+)")
WROTE: re.Pattern[str] = re.compile(
    r"^wrote (.+) \(\d+x\d+ px, (\d+) frames of \d+x\d+ px in (\d+) columns\)$",
    re.MULTILINE,
)
FRAME_TIME: re.Pattern[str] = re.compile(r"^\s*#1 ([\d.]+)ms", re.MULTILINE)


class FilmError(Exception):
    """A film that could not be drawn or encoded."""


@dataclass(frozen=True)
class Shown:
    recording: str
    start: str
    end: str


@dataclass(frozen=True)
class Mechanic:
    name: str
    level: str
    shown: tuple[Shown, ...]


@dataclass(frozen=True)
class Film:
    """A film's frames, `%05d.png` from 0 in `frames`, and how many of them the page shows."""

    frames: Path
    count: int
    drawn: int
    kind: str = ""
    data: bytes = b""


# Draws `shown` of the checkout at `tree` in a layout into a folder, and returns how many
# frames it drew.
Shoot = Callable[[Path, Shown, str, Path], int]
# The first `count` frames of a folder as a looping film: its media type and bytes.
Encode = Callable[[Path, int], tuple[str, bytes]]


@dataclass(frozen=True)
class Week:
    """The page's parts that follow the films."""

    numbers: str
    failures: tuple[str, ...] | None
    ideas: tuple[str, ...] | None


# The mechanics.


def _git(repo: Path, *args: str) -> str:
    done = subprocess.run(
        ["git", *args], cwd=repo, capture_output=True, text=True, check=False
    )
    if done.returncode != 0:
        raise ValueError(f"git {args[0]} failed: {done.stderr.strip()}")
    return done.stdout


def revision_before(repo: Path, since: datetime) -> str:
    found = _git(
        repo, "rev-list", "-1", f"--before={since.isoformat()}", "HEAD"
    ).strip()
    if not found:
        raise ValueError(f"git has no commit before {since.isoformat()}")
    return found


def chosen(repo: Path, before: str) -> list[Mechanic]:
    """The mechanics whose record was added or changed after the commit `before`, signature
    mechanics first and, among equals, the one that changed first."""
    changed = _git(
        repo, "diff", "--name-only", "--diff-filter=AMR", before, "HEAD", "--", RECORDS
    ).split()
    order = _git(
        repo,
        "log",
        "--reverse",
        "--format=",
        "--name-only",
        f"{before}..HEAD",
        "--",
        RECORDS,
    ).split()
    found: list[Mechanic] = []
    for name in sorted(changed, key=order.index):
        record = cast(Json, json.loads((repo / name).read_text(encoding="utf-8")))
        shown = cast(list[dict[str, str]], record["shown"])
        found.append(
            Mechanic(
                str(record["name"]),
                str(record["level"]),
                tuple(Shown(s["recording"], s["from"], s["to"]) for s in shown),
            )
        )
    return sorted(found, key=lambda m: LEVELS.index(m.level))


def recordings_at(repo: Path, revision: str) -> set[str]:
    """The recordings that existed at `revision`."""
    corpus = _git(repo, "show", f"{revision}:data/client/corpus.txt").splitlines()
    fixtures = cast(
        dict[str, list[dict[str, str]]],
        json.loads(_git(repo, "show", f"{revision}:data/client/fixtures.json")),
    )
    return {*corpus, *(fixture["name"] for fixture in fixtures["fixtures"])}


@contextmanager
def worktree(repo: Path, revision: str, folder: Path) -> Iterator[Path]:
    """A second worktree of `repo` at `revision`, removed afterwards."""
    _git(repo, "worktree", "add", "--detach", str(folder), revision)
    try:
        yield folder
    finally:
        _git(repo, "worktree", "remove", "--force", str(folder))


# The films.


def _run(command: list[str], cwd: Path) -> str:
    done = subprocess.run(command, cwd=cwd, capture_output=True, text=True, check=False)
    if done.returncode != 0:
        lines = done.stderr.strip().splitlines()
        raise FilmError("\n".join(lines[-3:]) or f"{command[0]} failed")
    return done.stdout


def _ffmpeg(folder: Path, *args: str) -> None:
    _run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", *args], folder)


def spans(start: float, end: float) -> list[tuple[float, float]]:
    """The spans, in ms, of the pictures that film `start` to `end`."""
    longest = MOST_FRAMES * 1000 / RATE
    out = [(start, min(start + longest, end))]
    while out[-1][1] < end:
        at = out[-1][1]
        out.append((at, min(at + longest, end)))
    return out


def shoot(tree: Path, shown: Shown, layout: str, folder: Path) -> int:
    """Draws the film with `just client film` in the checkout at `tree`."""

    def film(start: str, end: str, *more: str) -> str:
        return _run(
            [
                *("just", "client", "film", shown.recording),
                *("--from", start, "--to", end, "--seat", "you", "--layout", layout),
                *more,
            ],
            tree,
        )

    def moment(name: str) -> float:
        # A film of one frame at a moment prints that moment's time.
        found = FRAME_TIME.search(film(name, name, "--frames", "1"))
        if found is None:
            raise FilmError(f"the film of {name} printed no time")
        return float(found[1])

    count = 0
    for start, end in spans(moment(shown.start), moment(shown.end)):
        printed = film(
            f"{start:.3f}ms",
            f"{end:.3f}ms",
            *("--rate", str(RATE), "--frame-width", str(LAYOUTS[layout])),
        )
        found = WROTE.search(printed)
        if found is None:
            raise FilmError("the film printed no picture")
        frames, columns = int(found[2]), int(found[3])
        rows = -(-frames // columns)
        _ffmpeg(
            folder,
            *("-i", found[1], "-vf", f"untile={columns}x{rows}"),
            *("-frames:v", str(frames), "-start_number", str(count), "%05d.png"),
        )
        count += frames
    return count


def encode(folder: Path, count: int) -> tuple[str, bytes]:
    """The film as WebP or MP4, whichever is smaller."""
    frames = ("-framerate", str(RATE), "-i", "%05d.png", "-frames:v", str(count))
    _ffmpeg(
        folder,
        *frames,
        *("-vf", "pad=ceil(iw/2)*2:ceil(ih/2)*2", "-c:v", "libx264", "-crf", "28"),
        *("-pix_fmt", "yuv420p", "-movflags", "+faststart", "film.mp4"),
    )
    _ffmpeg(
        folder,
        *frames,
        *("-c:v", "libwebp_anim", "-loop", "0", "-quality", "60", "film.webp"),
    )
    found = [
        ("video/mp4", (folder / "film.mp4").read_bytes()),
        ("image/webp", (folder / "film.webp").read_bytes()),
    ]
    return min(found, key=lambda film: len(film[1]))


# The week.


@dataclass(frozen=True)
class Period:
    start: datetime
    end: datetime

    def holds(self, moment: str | None) -> bool:
        if not moment:
            return False
        return self.start <= datetime.fromisoformat(moment) < self.end


def failures(lines: Iterable[Json]) -> tuple[str, ...]:
    """One line for each mechanic and round the critic failed on some question."""
    out: list[str] = []
    for line in lines:
        failed = [q for q, score in line["scores"].items() if score == "fail"]
        if failed:
            out.append(
                f"{line['mechanic']}, round {line['round']}: failed question"
                f"{'s' if len(failed) > 1 else ''} {', '.join(failed)}"
            )
    return tuple(out)


def ideas(tickets: Iterable[Json], period: Period) -> tuple[str, ...]:
    """The `arena-idea:` lines that design tickets noted in `period`."""
    found: list[str] = []
    for ticket in tickets:
        if "sprint:design" not in (ticket.get("labels") or ()):
            continue
        notes = [(c["text"], c["at"]) for c in ticket.get("comments") or ()]
        notes.append((ticket.get("close_reason") or "", ticket.get("closed_at")))
        for text, at in notes:
            if period.holds(at):
                found += (idea.strip() for idea in IDEA.findall(text))
    return tuple(dict.fromkeys(found))


def read_week(since: datetime, now: datetime) -> Week:
    tickets = functools.cache(read_tickets)
    try:
        sources = Sources(tickets=tickets)
        numbers = report.text(report.gather(sources, None, now))
    except (ValueError, Missing) as error:
        numbers = f"The report could not be made: {error}"
    try:
        every = measures.sprint_tickets(tickets())
    except Missing as error:
        print(f"sprint gallery: tickets: {error}", file=sys.stderr)
        return Week(numbers, None, None)
    period = Period(since, now)
    return Week(
        numbers,
        failures(
            measures.critic_lines(t for t in every if period.holds(t.get("landed_at")))
        ),
        ideas(every, period),
    )


# The page.

STYLE = """
:root{color-scheme:light dark;--bg:#fafaf9;--surface:#fff;--ink:#1c1c1e;--ink-2:#57575c;
--line:rgba(20,20,30,.1)}
@media (prefers-color-scheme:dark){:root{--bg:#141416;--surface:#1e1e21;--ink:#ececee;
--ink-2:#a2a2a8;--line:rgba(255,255,255,.1)}}
*{box-sizing:border-box}
body{margin:0 auto;max-width:1600px;padding:16px;background:var(--bg);color:var(--ink);
font:15px/1.5 -apple-system,BlinkMacSystemFont,"Segoe UI",system-ui,sans-serif;
overflow-wrap:anywhere}
h1{font-size:32px;margin:16px 0 4px}h2{font-size:22px;margin:48px 0 8px}
h3{font-size:15px;margin:16px 0 8px}
p,small{color:var(--ink-2)}
.pair{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,420px),1fr));
gap:12px;margin-bottom:12px}
figure{margin:0;padding:8px;background:var(--surface);border:1px solid var(--line);
border-radius:12px}
figcaption{color:var(--ink-2);font-size:13px;margin-bottom:4px}
img,video{display:block;max-width:100%;max-height:80vh;margin:0 auto}
pre{white-space:pre-wrap;background:var(--surface);border:1px solid var(--line);
border-radius:12px;padding:16px;font-size:13px}
"""


@dataclass(frozen=True)
class Cell:
    """What one place on the page shows: a film, or words where there is none."""

    caption: str
    film: int | None = None
    words: str = ""


@dataclass(frozen=True)
class Section:
    mechanic: Mechanic
    # For each recording, its pairs of before and after, one pair for each layout.
    recordings: tuple[tuple[str, tuple[tuple[Cell, Cell], ...]], ...]


def _figure(cell: Cell, films: list[Film]) -> str:
    caption = cell.caption
    if cell.film is None:
        body = f"<p>{html.escape(cell.words)}</p>"
    else:
        film = films[cell.film]
        if film.count < film.drawn:
            caption += (
                f" (shortened from {film.drawn / RATE:.1f} s to"
                f" {film.count / RATE:.1f} s)"
            )
        source = f"data:{film.kind};base64,{base64.b64encode(film.data).decode()}"
        body = (
            f'<video src="{source}" autoplay loop muted playsinline></video>'
            if film.kind == "video/mp4"
            else f'<img src="{source}" alt="{html.escape(cell.caption)}">'
        )
    return f"<figure><figcaption>{html.escape(caption)}</figcaption>{body}</figure>"


def _list(found: tuple[str, ...] | None) -> str:
    if found is None:
        return "<p>Missing: the tickets could not be read.</p>"
    if not found:
        return "<p>None.</p>"
    return "<ul>" + "".join(f"<li>{html.escape(x)}</li>" for x in found) + "</ul>"


def page(
    since: datetime, sections: list[Section], films: list[Film], week: Week
) -> str:
    out = [
        '<!doctype html><html lang="en"><head><meta charset="utf-8">',
        '<meta name="viewport" content="width=device-width,initial-scale=1">',
        f"<title>Sunday gallery</title><style>{STYLE}</style></head><body>",
        "<h1>Sunday gallery</h1>",
        f"<p>What changed on screen since {since:%B} {since.day}, {since.year}.</p>",
    ]
    if any(film.count < film.drawn for film in films):
        out.append(
            "<p>The longest films are shortened to keep this page under 60 MB.</p>"
        )
    if not sections:
        out.append("<p>No mechanic's record changed.</p>")
    for section in sections:
        mechanic = section.mechanic
        out.append(
            f"<h2>{html.escape(mechanic.name)} <small>{mechanic.level}</small></h2>"
        )
        for recording, pairs in section.recordings:
            out.append(f"<h3>{html.escape(recording)}</h3>")
            for before, after in pairs:
                out.append(
                    f'<div class="pair">{_figure(before, films)}'
                    f"{_figure(after, films)}</div>"
                )
    out += [
        "<h2>The week's numbers</h2>",
        f"<pre>{html.escape(week.numbers)}</pre>",
        "<h2>The critic's failures</h2>",
        _list(week.failures),
        "<h2>Ideas that would contradict Arena</h2>",
        _list(week.ideas),
        "</body></html>",
    ]
    return "\n".join(out)


def fit(
    films: list[Film], build: Callable[[], str], encoder: Encode, limit: int
) -> str:
    """The page, with its longest films cut until it is at most `limit` bytes."""
    films[:] = [_encoded(film, encoder) for film in films]
    while len((text := build()).encode()) > limit:
        longest = max(range(len(films)), key=lambda i: films[i].count, default=None)
        if longest is None or films[longest].count <= 1:
            raise ValueError(
                f"the page is over {limit} bytes with its films at 1 frame"
            )
        shorter = replace(films[longest], count=films[longest].count * 3 // 4 or 1)
        films[longest] = _encoded(shorter, encoder)
    return text


def _encoded(film: Film, encoder: Encode) -> Film:
    kind, data = encoder(film.frames, film.count)
    return replace(film, kind=kind, data=data)


def make(
    repo: Path,
    since: datetime,
    scratch: Path,
    week: Week,
    shooter: Shoot = shoot,
    encoder: Encode = encode,
    limit: int = LIMIT,
) -> str:
    """The page's HTML. `scratch` is an empty folder for the frames and the worktree."""
    before = revision_before(repo, since)
    mechanics: list[Mechanic] = chosen(repo, before)
    existed: set[str] = recordings_at(repo, before) if mechanics else set()
    films: list[Film] = []

    def cell(caption: str, tree: Path, shown: Shown, layout: str) -> Cell:
        folder = scratch / f"film-{len(films)}"
        folder.mkdir(exist_ok=True)
        try:
            count = shooter(tree, shown, layout, folder)
        except FilmError as error:
            print(
                f"sprint gallery: {shown.recording}, {caption}: {error}",
                file=sys.stderr,
            )
            return Cell(caption, words=f"Could not be filmed: {error}")
        films.append(Film(folder, count, count))
        return Cell(caption, film=len(films) - 1)

    @functools.cache
    def pairs(old: Path, shown: Shown) -> tuple[tuple[Cell, Cell], ...]:
        out: list[tuple[Cell, Cell]] = []
        for layout in LAYOUTS:
            caption = f"Before, {layout}"
            earlier = (
                cell(caption, old, shown, layout)
                if shown.recording in existed
                else Cell(caption, words="new")
            )
            out.append((earlier, cell(f"After, {layout}", repo, shown, layout)))
        return tuple(out)

    def sections(old: Path) -> list[Section]:
        return [
            Section(m, tuple((s.recording, pairs(old, s)) for s in m.shown))
            for m in mechanics
        ]

    old = scratch / "before"
    if any(s.recording in existed for m in mechanics for s in m.shown):
        with worktree(repo, before, old):
            made = sections(old)
    else:
        made = sections(old)
    return fit(films, lambda: page(since, made, films, week), encoder, limit)


def since_date(text: str) -> datetime:
    """The start of a day in Pacific time."""
    return datetime.combine(date.fromisoformat(text), time(), PACIFIC)


def run(args: argparse.Namespace) -> int:
    now = datetime.now(PACIFIC)
    since = args.since or since_date((now.date() - timedelta(days=7)).isoformat())
    out: Path = args.out
    out.mkdir(parents=True, exist_ok=True)
    try:
        with tempfile.TemporaryDirectory(prefix="gallery-") as scratch:
            text = make(paths.REPO, since, Path(scratch), read_week(since, now))
    except (ValueError, FilmError) as error:
        print(f"sprint gallery: {error}", file=sys.stderr)
        return 1
    path = out / "gallery.html"
    path.write_text(text, encoding="utf-8")
    print(f"wrote {path} ({path.stat().st_size / 1e6:.1f} MB)")
    return 0


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    parser = commands.add_parser("gallery", help="The Sunday gallery")
    parser.add_argument(
        "--since", type=since_date, help="YYYY-MM-DD (default: seven days ago)"
    )
    parser.add_argument("--out", type=Path, required=True, help="The folder to write")
    parser.set_defaults(func=run)
