"""`vl video pull` and `fleet`: the same Arena recordings on every fleet machine.

Recordings are added on a Mac, since only macOS can index them. Every machine runs `pull` on a
schedule (`[actions]` in ignite.toml): it copies from the Macs each indexed recording it lacks,
then tells them what it holds, which `fleet` prints. Pulling reaches a machine that was off when
a recording was added, and needs no login to Cygnus, whose Tailscale SSH asks for a browser.

No recording or index is ever deleted or replaced, only old event shots, which `video.cut_shot`
makes again. The copy goes over plain ssh with `tail` and `tar`: macOS
and Linux ship different rsyncs, which quote file names differently."""

from __future__ import annotations

import argparse
import json
import shlex
import shutil
import socket
import subprocess
import sys
import time
from dataclasses import dataclass
from pathlib import Path

from . import video

# The machines that index recordings, by their ssh names.
SOURCES = ("jarvis", "multivac")
MACHINES: tuple[str, ...] = (*SOURCES, "cygnus")
# Seconds that a shot cut from a video is kept.
SHOT_LIFE: float = 7 * 24 * 3600
# Disk space a copy must leave free.
RESERVE: int = 10 * 1024**3
SSH: tuple[str, ...] = (
    *("ssh", "-o", "BatchMode=yes", "-o", "ConnectTimeout=10"),
    *("-o", "ServerAliveInterval=15", "-o", "ServerAliveCountMax=4"),
    *("-o", "StrictHostKeyChecking=accept-new"),
)
# Prints a machine's recordings, with their sizes, and the ids of its finished indexes. Each
# index's timeline is written last.
LISTING = """
import json, os, pathlib
home = pathlib.Path.home()
movies, arena = home / "Movies/arena", home / "arena"
files = [f for f in movies.iterdir() if f.is_file()] if movies.is_dir() else []
print(json.dumps({
    "files": {f.name: f.stat().st_size for f in files},
    "indexed": [t.parent.name for t in arena.glob("*/timeline.txt")],
}))
"""


class FleetError(Exception):
    """A machine could not be reached or a copy failed; the message says which."""


@dataclass(frozen=True)
class Holding:
    """An indexed recording on another machine."""

    name: str
    file: str
    size: int


def machine() -> str:
    return socket.gethostname().split(".")[0].lower()


def ssh(host: str, command: str) -> list[str]:
    return [*SSH, host, command]


def ask(host: str, command: str, text: str = "") -> str:
    try:
        run = subprocess.run(
            ssh(host, command),
            input=text,
            capture_output=True,
            text=True,
            check=False,
            timeout=60,
        )
    except subprocess.TimeoutExpired as error:
        raise FleetError(f"{host} gave no answer in a minute") from error
    if run.returncode != 0:
        raise FleetError(f"{host}: {run.stderr.strip()[-500:]}")
    return run.stdout


def holdings(host: str) -> list[Holding]:
    """The recordings a machine has whole: the video and its index."""
    listing = json.loads(ask(host, "python3 -", LISTING))
    indexed = set(listing["indexed"])
    return [
        Holding(video.video_id(Path(file)), file, int(size))
        for file, size in sorted(listing["files"].items())
        if Path(file).suffix.lower() in video.RECORDINGS
        and video.video_id(Path(file)) in indexed
    ]


def held() -> set[str]:
    """The recordings this machine has whole."""
    return {n for n in video.known() if (video.root() / n / "timeline.txt").is_file()}


def copy_video(host: str, holding: Holding) -> None:
    """Copies a video, going on from what an interrupted copy left."""
    part = video.MOVIES / ".incoming" / holding.file
    part.parent.mkdir(parents=True, exist_ok=True)
    have = part.stat().st_size if part.is_file() else 0
    if have > holding.size:
        part.unlink()
        have = 0
    if have < holding.size:
        path = shlex.quote(f"Movies/arena/{holding.file}")
        with part.open("ab") as out:
            run = subprocess.run(
                ssh(host, f"tail -c +{have + 1} {path}"),
                stdin=subprocess.DEVNULL,
                stdout=out,
                stderr=subprocess.PIPE,
                check=False,
            )
        if run.returncode != 0 or part.stat().st_size != holding.size:
            raise FleetError(f"{host}: {holding.name} came in part; pull again")
    part.replace(video.MOVIES / holding.file)


def copy_index(host: str, name: str) -> None:
    """Copies an index without the filmstrips and shots, which are cut from the video."""
    incoming = video.root() / ".incoming"
    shutil.rmtree(incoming / name, ignore_errors=True)
    incoming.mkdir(parents=True, exist_ok=True)
    folder = shlex.quote(f"./{name}")
    # The options come first: BSD tar and GNU tar both read them there.
    skip = " ".join(f"--exclude=./{shlex.quote(name)}/{n}" for n in ("film", "shots"))
    pack = f"tar -C arena {skip} -cf - {folder}"
    with subprocess.Popen(
        ssh(host, pack), stdin=subprocess.DEVNULL, stdout=subprocess.PIPE
    ) as sender:
        unpack = subprocess.run(
            ["tar", "-C", str(incoming), "-xf", "-"], stdin=sender.stdout, check=False
        )
    if sender.returncode != 0 or unpack.returncode != 0:
        raise FleetError(f"{host}: could not copy the index of {name}")
    target = video.root() / name
    if target.exists():  # Never replace what is here: an index begun on this machine.
        raise FleetError(f"{target} has no timeline; index {name} here or remove it")
    (incoming / name).replace(target)


def drop_old_shots() -> None:
    """Deletes the shots cut over a week ago whose video is here to cut them from again."""
    for name in video.known():
        for shot in (video.root() / name / "shots").glob("*.jpg"):
            if time.time() - shot.stat().st_mtime > SHOT_LIFE:
                shot.unlink(missing_ok=True)


def report(host: str, note: str) -> None:
    """Tells `host` what this machine holds."""
    record = {"held": sorted(held()), "note": note, "at": time.time()}
    path = shlex.quote(f"arena/.machines/{machine()}.json")
    save = f"mkdir -p arena/.machines && cat > {path}.part && mv {path}.part {path}"
    ask(host, save, json.dumps(record))


def pull(_: argparse.Namespace) -> int:
    """Copies the missing recordings. A machine that is off or a full disk is not a failure of
    the scheduled run, which comes again: `fleet` shows what is missing and why."""
    notes: list[str] = []
    reached: list[str] = []
    failed = False
    for host in (host for host in SOURCES if host != machine()):
        try:
            offered = holdings(host)
        except FleetError as error:
            print(error, file=sys.stderr)
            continue
        reached.append(host)
        for holding in offered:
            if holding.name in held():
                continue
            video.MOVIES.mkdir(parents=True, exist_ok=True)
            if shutil.disk_usage(video.MOVIES).free < holding.size + RESERVE:
                notes.append(f"no room for {holding.name}")
                continue
            try:
                if holding.name not in video.known():
                    copy_video(host, holding)
                if not (video.root() / holding.name / "timeline.txt").is_file():
                    copy_index(host, holding.name)
                print(f"copied {holding.name} from {host}", flush=True)
            except FleetError as error:
                print(error, file=sys.stderr)
                notes.append(str(error))
                failed = True
    for host in reached:
        try:
            report(host, "; ".join(notes))
        except FleetError as error:
            print(error, file=sys.stderr)
    drop_old_shots()
    print("\n".join([f"{len(held())} recordings here", *notes]))
    return 1 if failed else 0


def fleet(_: argparse.Namespace) -> int:
    """Prints what each machine lacks of this one's recordings, as of its last pull."""
    here = held()
    print(f"{machine()}: {len(here)} recordings (this machine)")
    behind = False
    for name in (name for name in MACHINES if name != machine()):
        saved = video.root() / ".machines" / f"{name}.json"
        if not saved.is_file():
            print(f"{name}: has not reported here")
            behind = True
            continue
        record = json.loads(saved.read_text())
        missing = sorted(here - set(record["held"]))
        minutes = (time.time() - float(record["at"])) / 60
        state = f"lacks {' '.join(missing)}" if missing else "has them all"
        note = f" ({record['note']})" if record["note"] else ""
        print(f"{name}: {state}{note}, {minutes:.0f} minutes ago")
        behind |= bool(missing)
    return 1 if behind else 0


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser("pull", help="copy the recordings this machine lacks")
    p.set_defaults(func=pull)
    p = commands.add_parser("fleet", help="which machines have this one's recordings")
    p.set_defaults(func=fleet)
