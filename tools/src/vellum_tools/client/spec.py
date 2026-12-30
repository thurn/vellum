"""`just client spec <card>... [moment]`: cards' spec moments as the client shows them, in text.

The web interface's `just specs <card> --describe` lists each moment of a card's spec. the client
already records every one as `<card>/<moment>` (`just client list <card>`); this command prints
what the `specs` skill's web side gives, from each seat: the prompts of `just client info`, the
`just client tree` at each prompt (cut to `TREE_LINES` lines) and the result of `just client check`.
`just client describe` makes all of them in one process, however many cards are named.
`--film` also draws each moment (`just client film`) and prints the pictures' paths. It runs the
`just client` commands rather than the programs, so the cargo build and the recordings pack are
handled as for each of them alone. Each finished film is kept (`spec_films`), so a run that was
interrupted draws only the missing ones when it is run again.
"""

from __future__ import annotations

import argparse
import json
import os
import shlex
import subprocess
import sys
from pathlib import Path
from typing import TypedDict

from .. import specs, system
from ..paths import BY
from . import cargo, paths
from .command import Command
from .pack import PACK_ENV
from .spec_films import Films, recording_digests, renderer_digest

# The most lines of a tree printed for one prompt, so the output stays bounded.
TREE_LINES = 40
# How many frames `--film` draws of each moment.
FILM_FRAMES = 12
SEATS = ("you", "opponent")
LAYOUTS = ("desktop", "phone")


class Printed(TypedDict):
    """What one command of `just client describe` printed, and its exit status."""

    code: int
    text: str


class Tree(Printed):
    at: str


class Moment(TypedDict):
    """One recording of the pack, as `just client describe` reports it."""

    card: str
    recording: str
    seat: str
    layout: str | None
    info: Printed
    trees: list[Tree]
    check: Printed


def run_client(arguments: list[str]) -> tuple[int, str]:
    """`just client <arguments>`: its exit status and its text (standard error included)."""
    done = subprocess.run(
        [*BY, "client", *arguments],
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        check=False,
    )
    return done.returncode, done.stdout


def moments(
    slugs: list[str], moment: str | None, seats: tuple[str, ...], layout: str | None
) -> list[Moment] | None:
    """Every moment of each of `slugs`' specs (only `moment` when given) from each of `seats`,
    in each layout, in the order `just client list` prints them; None, having printed why, when
    the client could not describe them."""
    arguments = ["describe", *slugs, f"--seats={','.join(seats)}"]
    if layout:
        layouts = LAYOUTS if layout == "both" else (layout,)
        arguments.append(f"--layouts={','.join(layouts)}")
    if moment:
        arguments.append(f"--moment={moment}")
    code, text = run_client(arguments)
    if code != 0:
        print(text, file=sys.stderr, end="")
        return None
    return json.loads(text.splitlines()[-1])["moments"]


def films(slugs: list[str]) -> Films:
    """The finished films, matched against `slugs`' recordings as they are now. When the pack of
    those recordings cannot be read, every film is drawn."""
    pack_file = os.environ.get(PACK_ENV)
    if not pack_file:
        code, text = run_client(["record", "--cards", *slugs])
        if code == 0:
            pack_file = text.strip().splitlines()[-1]
    try:
        recordings = recording_digests(Path(pack_file)) if pack_file else {}
    except (OSError, ValueError) as error:
        print(f"spec: every film is drawn again: {error}", file=sys.stderr)
        recordings = {}
    return Films(recordings, renderer_digest() if recordings else "")


def cut(text: str, command: str) -> str:
    """`text` with at most `TREE_LINES` lines, and a notice of how many are left out."""
    lines = text.splitlines()
    if len(lines) <= TREE_LINES:
        return text.rstrip("\n")
    left = len(lines) - TREE_LINES
    notice = f"... {left} more lines (run `{command}` for all)"
    return "\n".join([*lines[:TREE_LINES], notice])


def reproduce(command: list[str]) -> str:
    return "just client " + shlex.join(command)


def describe(m: Moment, film: Films | None) -> tuple[list[str], int]:
    """The lines that describe one moment from one seat, and the worst exit status of the
    commands that made them."""
    recording = m["recording"]
    view = ["--seat", m["seat"]]
    layout = m["layout"]
    if layout:
        view += ["--layout", layout]
    info, checked = m["info"], m["check"]
    worst = max(info["code"], checked["code"], *(t["code"] for t in m["trees"]))
    out = [f"## {recording} {shlex.join(view)}"]
    command = ["info", recording, *view]
    out.append(cut(info["text"].rstrip("\n"), reproduce(command)))
    for tree in m["trees"]:
        command = ["tree", recording, *view, "--at", tree["at"]]
        out.append(cut(tree["text"].rstrip("\n"), reproduce(command)))
    # `check` prints the faults, or its summary line saying there are none.
    text = checked["text"].rstrip("\n")
    out.append(text if checked["code"] != 0 else f"no fault: {text.splitlines()[-1]}")
    if film:
        code, pictured = film.draw(
            ["film", recording, *view, "--frames", str(FILM_FRAMES)], run_client
        )
        worst = max(worst, code)
        out.append(pictured.rstrip("\n"))
    return out, worst


def cards_and_moment(words: list[str]) -> tuple[list[str], str | None]:
    """`words` as card names, and the moment when the second of two words names no card."""
    if len(words) == 2 and specs.slug(words[1]) not in specs.implemented():
        return words[:1], words[1]
    return words, None


def run_spec(args: argparse.Namespace) -> int:
    if cargo.has_cloud_session():
        # Refuse before resolving card names or spawning the describe command. Cargo checks
        # again under the build lock because preparation and other processes can use space.
        try:
            with system.file_lock(paths.build_lock()):
                cargo.require_build_space("debug", cloud=True)
        except SystemExit as error:
            print(error, file=sys.stderr)
            return 2
    cards, moment = cards_and_moment(args.cards)
    slugs = specs.resolve(cards)
    if slugs is None:
        return 2
    seats = SEATS if args.seat == "both" else (args.seat,)
    found = moments(slugs, moment, seats, args.layout)
    if found is None:
        return 2
    worst = 0
    film = films(slugs) if args.film else None
    for m in found:
        lines, code = describe(m, film)
        worst = max(worst, code)
        # Flushed, so that an interrupted run has reported every moment it finished.
        print("\n".join(lines), end="\n\n", flush=True)
    shown = {m["card"] for m in found}
    missing = [s for s in slugs if s not in shown]
    for slug in missing:
        print(f"spec: no moments of {slug} to show", file=sys.stderr)
    if missing:
        return 2
    return 1 if worst else 0


def spec_arguments(parser: argparse.ArgumentParser) -> None:
    parser.add_argument(
        "cards",
        nargs="+",
        metavar="card",
        help="cards' names or slugs; after one card, one moment of its spec",
    )
    parser.add_argument("--seat", choices=(*SEATS, "both"), default="both")
    parser.add_argument("--layout", choices=(*LAYOUTS, "both"))
    parser.add_argument(
        "--film", action="store_true", help="also draw each moment as a film strip"
    )


COMMANDS: tuple[Command, ...] = (
    Command(
        "spec",
        "cards' spec moments from both seats: prompts, trees and checks",
        (
            ("just client spec counterspell", "every moment, from both seats"),
            (
                "just client spec counterspell island --layout both",
                "two cards' moments in both layouts",
            ),
            (
                "just client spec counterspell counters-a-spell-into-its-owners-graveyard --seat you --film",
                "one moment from your seat, with its film",
            ),
        ),
        run_spec,
        spec_arguments,
    ),
)


def main_for(argv: list[str]) -> int:
    """Parses `argv` as `just client spec` does and runs it."""
    parser = argparse.ArgumentParser(prog="just client spec")
    spec_arguments(parser)
    return run_spec(parser.parse_args(argv))
