"""`vl video pull`, `fleet` and `retire`: the same Arena recordings on every fleet machine.

Recordings are added on a Mac, since only macOS can index them. Every machine runs `pull` on a
schedule (`[actions]` in ignite.toml): it copies from the Macs each indexed recording it lacks,
then tells them what it holds, which `fleet` prints. Pulling reaches a machine that was off when
a recording was added, and needs no login to Cygnus, whose Tailscale SSH asks for a browser.

`pull` replaces nothing, and deletes only old event shots, which `video.cut_shot` makes again,
and the videos that `retire` retired on one of the Macs. A video is about nine tenths of what a
recording takes. A retired one keeps its index, which `find` and `card` still search, and a shot
of each moment that a tracked file cites, which are copied before a machine deletes its video.
The list of retired recordings (`.retired.json` in the index folder) spreads with each pull, so
no machine copies one again, and `vl video add` takes a recording off it. The copy goes over plain ssh with `tail` and `tar`: macOS
and Linux ship different rsyncs, which quote file names differently."""

from __future__ import annotations

import argparse
import json
import re
import shlex
import shutil
import socket
import subprocess
import sys
import time
from dataclasses import dataclass
from pathlib import Path

from . import paths, video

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
# index's timeline is written last. `retired` is its list of retired recordings.
LISTING = """
import json, os, pathlib
home = pathlib.Path.home()
movies, arena = home / "Movies/arena", home / "arena"
files = [f for f in movies.iterdir() if f.is_file()] if movies.is_dir() else []
retired = arena / ".retired.json"
print(json.dumps({
    "files": {f.name: f.stat().st_size for f in files},
    "indexed": [t.parent.name for t in arena.glob("*/timeline.txt")],
    "retired": json.loads(retired.read_text()) if retired.is_file() else {},
}))
"""


class FleetError(Exception):
    """A machine could not be reached or a copy failed; the message says which."""


# When each recording was last retired or added again: `{id: {"retired": bool, "at": seconds}}`.
Retired = dict[str, dict[str, float]]
CITED_WITHIN = 200
CLOCK = r"\d+(?::\d\d){1,2}(?:\.\d+)?"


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


def retired_file() -> Path:
    return video.root() / ".retired.json"


def marks() -> Retired:
    path = retired_file()
    return json.loads(path.read_text()) if path.is_file() else {}


def retired() -> set[str]:
    """The recordings whose video no machine should hold."""
    return {name for name, mark in marks().items() if mark["retired"]}


def merge(other: Retired) -> None:
    """Takes over another machine's marks. The later mark of a recording holds."""
    mine = marks()
    merged = dict(mine)
    for name, mark in other.items():
        if name not in merged or merged[name]["at"] < mark["at"]:
            merged[name] = mark
    if merged != mine:
        video.root().mkdir(parents=True, exist_ok=True)
        part = retired_file().with_suffix(".part")
        part.write_text(json.dumps(merged, indent=1))
        part.replace(retired_file())


def set_retired(name: str, value: bool) -> None:
    merge({name: {"retired": value, "at": time.time()}})


def restored(name: str) -> None:
    """A recording someone adds again is wanted again."""
    if name in retired():
        set_retired(name, False)


def holdings(host: str) -> tuple[list[Holding], Retired]:
    """The recordings a machine has whole, the video and its index, and its marks."""
    listing = json.loads(ask(host, "python3 -", LISTING))
    indexed = set(listing["indexed"])
    whole = [
        Holding(video.video_id(Path(file)), file, int(size))
        for file, size in sorted(listing["files"].items())
        if Path(file).suffix.lower() in video.RECORDINGS
        and video.video_id(Path(file)) in indexed
    ]
    return whole, listing["retired"]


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


def copy_shots(host: str, name: str) -> None:
    """Copies the shots another machine kept of a retired recording that this one lacks."""
    folder = shlex.quote(f"arena/{name}/shots")
    pack = f"if [ -d {folder} ]; then tar -C {folder} -cf - .; fi"
    target = video.root() / name / "shots"
    target.mkdir(parents=True, exist_ok=True)
    run = subprocess.run(
        ssh(host, pack), stdin=subprocess.DEVNULL, capture_output=True, check=False
    )
    if run.returncode != 0:
        raise FleetError(f"{host}: could not copy the shots of {name}")
    if run.stdout:
        unpack = subprocess.run(
            ["tar", "-C", str(target), "-xf", "-"], input=run.stdout, check=False
        )
        if unpack.returncode != 0:
            raise FleetError(f"{host}: the shots of {name} came in part")


def cited(name: str, root: Path = paths.REPO) -> list[str]:
    """The times of the recording that a tracked file cites: in text, each clock time in the
    `CITED_WITHIN` characters after its id, and in JSON, those of an object that names it. A
    time that belongs to another recording costs one needless shot."""
    done = subprocess.run(
        ["git", "-C", str(root), "grep", "-lzF", "-e", name],
        capture_output=True,
        text=True,
        check=False,
    )
    found: set[str] = set()

    def walk(value: object) -> None:
        if isinstance(value, dict):
            if value.get("recording") == name:
                strings = [v for v in value.values() if isinstance(v, str)]
                found.update(v for v in strings if re.fullmatch(CLOCK, v))
            for each in value.values():
                walk(each)
        elif isinstance(value, list):
            for each in value:
                walk(each)

    for file in filter(None, done.stdout.split("\0")):
        text = (root / file).read_text(encoding="utf-8")
        for part in text.split(name)[1:]:
            found.update(re.findall(CLOCK, part[:CITED_WITHIN]))
        if file.endswith(".json"):
            walk(json.loads(text))
    return sorted(found, key=video.parse_clock)


def retire(args: argparse.Namespace) -> int:
    """Deletes recordings' videos here and marks them, so that every machine's next pull
    deletes its own. Each keeps its index and a shot of each cited moment."""
    if machine() not in SOURCES:
        print(f"run `retire` on {' or '.join(SOURCES)}: they are what the others copy")
        return 1
    known = video.known()
    names = [str(name).strip("-") for name in args.video]
    for name in names:
        if name not in known and name not in retired():
            print(f"{name}: no recording here has this id", file=sys.stderr)
            return 1
        if name in known and not (video.root() / name / "timeline.txt").is_file():
            print(
                f"{name}: not indexed, so nothing of it would be left", file=sys.stderr
            )
            return 1
    for name in names:
        if (source := known.get(name)) is None:
            print(f"{name}: retired already")
            continue
        kept = 0
        for at in cited(name):
            try:
                video.cut_shot(name, f"shots/{video.shot_name(video.parse_clock(at))}")
                kept += 1
            except video.VideoError as error:  # Another recording's time, past the end.
                print(error, file=sys.stderr)
        size = source.stat().st_size
        set_retired(name, True)
        source.unlink()
        print(f"{name}: deleted {size / 1024**3:.1f} GB, kept {kept} cited shots")
    print("the other machines delete theirs within 30 minutes: `vl video fleet`")
    return 0


def drop_retired(hosts: list[str]) -> list[str]:
    """Deletes the videos here that are retired, after copying the shots kept of each."""
    dropped: list[str] = []
    for name, source in video.known().items():
        if name not in retired():
            continue
        for host in hosts:
            copy_shots(host, name)
        source.unlink()
        dropped.append(name)
    return dropped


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
    offers: list[tuple[str, list[Holding]]] = []
    failed = False
    for host in (host for host in SOURCES if host != machine()):
        try:
            offered, theirs = holdings(host)
        except FleetError as error:
            print(error, file=sys.stderr)
            continue
        merge(theirs)
        reached.append(host)
        offers.append((host, offered))
    try:
        for name in drop_retired(reached):
            print(f"deleted the video of {name}, which is retired", flush=True)
    except FleetError as error:
        print(error, file=sys.stderr)
        notes.append(str(error))
        failed = True
    # Every Mac's marks are known by now, so no recording that one of them retired is copied
    # from another that still has it.
    for host, offered in offers:
        for holding in offered:
            if holding.name in held() or holding.name in retired():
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
    """Prints what each machine lacks of this one's recordings, and which retired ones it still
    holds, as of its last pull."""
    here = held() - retired()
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
        if still := sorted(set(record["held"]) & retired()):
            state += f", still holds the retired {' '.join(still)}"
        note = f" ({record['note']})" if record["note"] else ""
        print(f"{name}: {state}{note}, {minutes:.0f} minutes ago")
        behind |= bool(missing or still)
    return 1 if behind else 0


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser("pull", help="copy the recordings this machine lacks")
    p.set_defaults(func=pull)
    p = commands.add_parser("fleet", help="which machines have this one's recordings")
    p.set_defaults(func=fleet)
    p = commands.add_parser(
        "retire",
        help="delete recordings' videos on every machine, keeping their indexes",
    )
    p.add_argument("video", nargs="+", help="a recording's id")
    p.set_defaults(func=retire)
