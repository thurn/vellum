"""`vl video search`, `preview` and `add`: new Arena recordings from YouTube.

`search` lists what YouTube has, `preview` tiles moments of a video into one image without
downloading the rest of it, and `add` downloads the chosen ones into ~/Movies/arena and indexes
them. The other fleet machines then copy them (video_fleet.py). yt-dlp talks to YouTube.
"""

from __future__ import annotations

import argparse
import json
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any

from . import video, video_fleet

WATCH = "https://www.youtube.com/watch?v="
# 1080 lines, the size the index's regions are read at, then the most frames a second, to study
# motion. The order holds for the audio too: preferring small files took a French dub.
FORMAT: tuple[str, ...] = ("-f", "bv*+ba/b", "-S", "res:1080,fps")
# Where a preview looks, as parts of the video's length: the draft or deck first, then games.
MOMENTS = (0.05, 0.15, 0.3, 0.5, 0.7, 0.9)
# A listing or one second of video that takes longer than this has hung.
PATIENCE = 120
Info = dict[str, Any]


def youtube_id(text: str) -> str:
    """The id in a YouTube address, or the id itself."""
    match = re.search(r"(?:[?&]v=|youtu\.be/|/live/|/shorts/)([\w-]{11})", text)
    name = match.group(1) if match else text
    if not re.fullmatch(r"[\w-]{11}", name):
        raise video.VideoError(f"{text}: not a YouTube address or id")
    return name


def yt_dlp(*args: str, timeout: float | None = PATIENCE) -> str:
    """Runs yt-dlp, through uv where it is not installed, and gives what it printed."""
    program = ["yt-dlp"] if shutil.which("yt-dlp") else ["uvx", "yt-dlp"]
    try:
        run = subprocess.run(
            [*program, "--no-playlist", *args],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            check=False,
            timeout=timeout,
        )
    except subprocess.TimeoutExpired as error:
        raise video.VideoError(f"yt-dlp gave no answer in {timeout:g} s") from error
    if run.returncode != 0:
        raise video.VideoError(
            f"yt-dlp failed (YouTube often breaks old versions: update yt-dlp):\n"
            f"{run.stderr.strip()[-1500:]}"
        )
    return run.stdout


def candidates(
    results: list[Info], shortest: float, longest: float, have: set[str]
) -> list[str]:
    """A line per finished video of a length in minutes from `shortest` to `longest`, once
    each, in the order YouTube gave them."""
    lines: dict[str, str] = {}
    for entry in results:
        name, seconds = str(entry["id"]), float(entry.get("duration") or 0)
        if entry.get("live_status") in ("is_live", "is_upcoming"):
            continue
        if not shortest * 60 <= seconds <= longest * 60:
            continue
        lines.setdefault(
            name,
            f"{name}  {'have' if name.strip('-') in have else '-':<4} "
            f"{video.clock(seconds, 0):>8}  {entry.get('view_count') or 0:>8} views  "
            f"{str(entry.get('channel') or '?')[:24]:<24}  {entry.get('title')}",
        )
    return list(lines.values())


def search(args: argparse.Namespace) -> int:
    def look(query: str) -> list[Info]:
        wanted = f"ytsearch{int(args.limit)}:{query}"
        found = json.loads(yt_dlp("--flat-playlist", "-J", wanted))
        return list(found.get("entries") or [])

    try:
        with ThreadPoolExecutor(max_workers=4) as pool:
            results = [entry for part in pool.map(look, args.query) for entry in part]
        shortest, longest = float(args.shortest), float(args.longest)
    except (video.VideoError, ValueError) as error:
        print(error, file=sys.stderr)
        return 1
    print("\n".join(candidates(results, shortest, longest, set(video.known()))))
    return 0


def preview_one(name: str) -> str:
    """Saves the sheet of one video's moments, and describes both."""
    with tempfile.TemporaryDirectory(prefix="arena-preview-") as made:
        folder: Path = Path(made)
        saved: Path = folder / "info.json"
        saved.write_text(yt_dlp("-J", *FORMAT, WATCH + name))
        info: Info = json.loads(saved.read_text())
        length = float(info.get("duration") or 0)
        if not length:
            raise video.VideoError(f"{name}: no length, so it is live or not a video")

        def still(item: tuple[int, float]) -> None:
            n, t = item
            clip = folder / f"clip{n}.mp4"
            # The saved description spares asking YouTube about the video again.
            yt_dlp(
                *("-q", "--load-info-json", str(saved)),
                *("-f", "bv[height<=1080][ext=mp4]/bv/b", "-S", "res:1080,+size"),
                *("--download-sections", f"*{t:.0f}-{t + 1:.0f}"),
                *("--force-overwrites", "-o", str(clip)),
            )
            shot = str(folder / f"{n}.jpg")
            size = "scale=960:540:force_original_aspect_ratio=decrease"
            # The JPEG encoder refuses the limited-range colors that some videos have.
            size += ",pad=960:540:-1:-1,format=yuvj420p"
            video.ffmpeg("-i", str(clip), "-frames:v", "1", "-vf", size, shot)

        times = [length * part for part in MOMENTS]
        with ThreadPoolExecutor(max_workers=len(times)) as pool:
            list(pool.map(still, enumerate(times)))
        sheet = video.root() / "preview" / f"{name}.jpg"
        sheet.parent.mkdir(parents=True, exist_ok=True)
        tile = ("-vf", "tile=2x3:padding=4", "-frames:v", "1", "-q:v", "3")
        video.ffmpeg("-start_number", "0", "-i", f"{folder}/%d.jpg", *tile, str(sheet))
    date = str(info.get("upload_date") or "?")
    return (
        f"{name}  {info.get('title')}\n"
        f"  {info.get('channel')}, uploaded {date}, {video.clock(length, 0)}, "
        f"{info.get('width')}x{info.get('height')} at {info.get('fps')} fps\n"
        f"  frames at {' '.join(video.clock(t, 0) for t in times)}\n  {sheet}"
    )


def preview(args: argparse.Namespace) -> int:
    """One video at a time: each already takes six connections."""
    failed = False
    for text in args.video:
        try:
            print(preview_one(youtube_id(text)), flush=True)
        except video.VideoError as error:
            print(error, file=sys.stderr)
            failed = True
    return 1 if failed else 0


def download(name: str) -> Path:
    """Downloads a video beside the recordings, and moves it among them once it is whole, so
    that nothing indexes or copies a part of one."""
    incoming = video.MOVIES / ".incoming" / name
    incoming.mkdir(parents=True, exist_ok=True)
    print(f"downloading {name}", flush=True)
    template = str(incoming / "%(title).150B [%(id)s].%(ext)s")
    yt_dlp("-q", *FORMAT, "-o", template, WATCH + name, timeout=None)
    found = list(video.recordings(incoming).values())
    if len(found) != 1:
        raise video.VideoError(f"{name}: yt-dlp left {len(found)} files in {incoming}")
    target = video.MOVIES / found[0].name
    found[0].replace(target)
    shutil.rmtree(incoming)
    return target


def obtain(text: str) -> Path | None:
    """The recording of a video, downloaded if it is not here; None when that failed."""
    try:
        name = youtube_id(text)
        source = video.known().get(name.strip("-")) or download(name)
    except (video.VideoError, OSError) as error:
        print(error, file=sys.stderr)
        return None
    video_fleet.restored(video.video_id(source))
    print(source, flush=True)
    return source


def add(args: argparse.Namespace) -> int:
    """Downloads the videos, a few at once, and indexes each in turn as it arrives. One that is
    here already is not downloaded again, so a run that was cut short is run again."""
    if sys.platform != "darwin":
        print("run `add` on a fleet Mac: indexing needs macOS", file=sys.stderr)
        return 1
    failed = False
    with ThreadPoolExecutor(max_workers=3) as pool:
        for source in pool.map(obtain, dict.fromkeys(args.video)):
            if source is None:
                failed = True
            elif not (video.root() / video.video_id(source) / "timeline.txt").is_file():
                failed |= video.index_one(str(source), args) != 0
    print("the other machines copy new recordings every 30 minutes: `vl video fleet`")
    return 1 if failed else 0


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser("search", help="list YouTube's videos for some queries")
    p.add_argument("query", nargs="+", help="each argument is one query")
    p.add_argument("--limit", default="15", help="results a query (default 15)")
    p.add_argument("--shortest", default="10", help="minutes (default 10)")
    p.add_argument("--longest", default="150", help="minutes (default 150)")
    p.set_defaults(func=search)

    p = commands.add_parser("preview", help="six frames of a YouTube video, tiled")
    p.add_argument("video", nargs="+", help="a YouTube address or id")
    p.set_defaults(func=preview)

    p = commands.add_parser("add", help="download YouTube videos and index them")
    p.add_argument("video", nargs="+", help="a YouTube address or id")
    p.add_argument("--jobs", default="6", help="recognizer processes (default 6)")
    p.set_defaults(func=add, fps="2", force=False)
