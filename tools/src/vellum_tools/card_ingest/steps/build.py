"""Step 1 of the landing rule: the card file compiles.

It builds `vellum_scenario` with the `scenarios` feature once, as the later steps run it. A
compile error names its file: the card of that file is rejected, its file deleted and the binary
built again. The build runs with `--keep-going`, so one round reports the errors of every card
crate, not just the first crate that fails. The loop has no round limit: each round that blames a
card deletes its file, so the files run out. A build that fails with an error naming no file of a
selected card rejects every card left as `build:unattributed`, since no later step can run.
A build script that panics because the printings of a token differ names the token's constant
(`printed::token::SPIRIT_TOKEN`) and no file. Those cards whose file uses that constant are
rejected as `build:token-printings`, so the cards that do not use it are still built.

A card crate's build script (`vellum_card_build`) fails the whole crate when one card file is
wrong, and cargo then names the crate, not the file. The script's own stderr is read for the
files and card names it mentions. When it names none, the crate's cards are bisected: halves of
its files are hidden until the script fails on one card alone, so one bad file rejects only
itself, as `build:script` with the script's message as its detail.
"""

from __future__ import annotations

import re
from typing import TYPE_CHECKING

from ... import card_check, progress

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report

COMMAND: list[str] = [
    "cargo",
    "build",
    "--keep-going",
    "--quiet",
    "-p",
    "vellum_cards",
    "--features",
    "scenarios",
    "--bin",
    "vellum_scenario",
]

# Where rustc says an error is: `  --> cards/cards_1993/lea/bad_card.rs:4:9`.
LOCATION: re.Pattern[str] = re.compile(r"^\s*--> (\S+?\.rs):\d+")
# rustc's error code: `error[E0425]: cannot find value ...`.
CODE: re.Pattern[str] = re.compile(r"^error\[(E\d+)\]")


def blamed(output: str, cards: list[Card]) -> dict[Card, str]:
    """The cards among `cards` whose file an error of `output` names, each with that error's
    first line."""
    found: dict[Card, str] = {}
    error: str | None = None
    for line in output.splitlines():
        if line.startswith("error"):
            error = line.strip()
        elif line.startswith("warning"):
            error = None
        elif error is not None and (where := LOCATION.match(line)) is not None:
            named = where.group(1).replace("\\", "/")
            for card in cards:
                if card not in found and named.endswith(
                    f"{card.path.parent.name}/{card.path.name}"
                ):
                    found[card] = error
    return found


# The build script's panic for a token whose printings differ and that no card chooses.
TOKEN_PRINTINGS: re.Pattern[str] = re.compile(
    r"(printed::token::([A-Z0-9_]+): the store's printings of .* differ)"
)


def uses_token(card: Card, constant: str) -> bool:
    """Whether the card's file spells the token `constant`, as `printed::token::SPIRIT_TOKEN`
    or as `Token::SpiritToken`."""
    camel = "".join(part.capitalize() for part in constant.split("_"))
    try:
        source = card.path.read_text(encoding="utf-8")
    except OSError:
        return False
    return f"printed::token::{constant}" in source or f"Token::{camel}" in source


def blamed_for_tokens(output: str, cards: list[Card]) -> dict[Card, str]:
    """The cards among `cards` that use a token that `output` says has differing printings,
    each with that panic's message."""
    found: dict[Card, str] = {}
    for message, constant in TOKEN_PRINTINGS.findall(output):
        for card in cards:
            if card not in found and uses_token(card, constant):
                found[card] = message
    return found


# `error: failed to run custom build command for `cards_2005 v0.1.0 (/path)``.
SCRIPT: re.Pattern[str] = re.compile(r"failed to run custom build command for `(\S+) ")
HIDDEN = ".hidden"


def script_failures(output: str) -> dict[str, str]:
    """The message of each card crate's failed build script in `output`, by crate name: the
    stderr cargo prints after `--- stderr`, whose first line is the panic's location."""
    found: dict[str, str] = {}
    crate: str | None = None
    in_stderr = False
    lines: list[str] = []
    for line in [*output.splitlines(), "error: end"]:
        if line.startswith("error"):
            if crate is not None:
                found[crate] = "\n".join(lines).strip() or "build script failed"
            where = SCRIPT.search(line)
            crate, in_stderr, lines = (where.group(1) if where else None), False, []
        elif crate is not None and line.strip() == "--- stderr":
            in_stderr = True
        elif in_stderr and line.strip():
            lines.append(line.strip())
    return found


def cause(message: str) -> str:
    """The line of a build script's stderr that says what is wrong, not where it panicked."""
    lines = [
        line
        for line in message.splitlines()
        if not line.startswith(("thread '", "note:", "stack backtrace"))
    ]
    return (lines or [message])[0]


def mentioned(message: str, cards: list[Card]) -> list[Card]:
    """The cards among `cards` whose file or name `message` mentions."""
    text = message.replace("\\", "/")
    return [
        card
        for card in cards
        if f"{card.path.parent.name}/{card.path.name}" in text
        or f"{card.path.parent.name}/{card.path.stem} " in text
        or f'"{card.name}"' in text
        or f"{card.name}:" in text
    ]


def script_fails(crate: str) -> str | None:
    """The message of `crate`'s build script with the card files now visible, else `None`."""
    result = card_check.command(["cargo", "build", "--quiet", "-p", crate])
    return script_failures(result.stdout + result.stderr).get(crate)


def bisect(crate: str, cards: list[Card], message: str) -> dict[Card, str]:
    """The cards of `cards` that make `crate`'s build script fail, each with its message. Only
    `cards` of the crate are visible while it runs, and every file is back afterwards. A group
    that fails only together, with no half failing, is blamed whole."""

    def show(shown: list[Card]) -> None:
        for card in cards:
            hidden = card.path.with_name(card.path.name + HIDDEN)
            if card in shown and hidden.is_file():
                hidden.rename(card.path)
            elif card not in shown and card.path.is_file():
                card.path.rename(hidden)

    def culprits(group: list[Card], message: str) -> dict[Card, str]:
        if len(group) == 1:
            return {group[0]: message}
        progress.say(f"ingest build: bisecting {crate}, {len(group)} cards")
        middle = len(group) // 2
        found: dict[Card, str] = {}
        for half in (group[:middle], group[middle:]):
            show(half)
            if (failure := script_fails(crate)) is not None:
                found.update(culprits(half, failure))
        return found or dict.fromkeys(group, message)

    try:
        show([])
        if script_fails(crate) is not None:
            return {}  # The crate fails with none of the cards, so no card is to blame.
        return culprits(cards, message)
    finally:
        show(cards)


def bucket(error: str) -> str:
    if TOKEN_PRINTINGS.search(error):
        return "build:token-printings"
    code = CODE.match(error)
    return f"build:{code.group(1) if code else 'error'}"


class Build:
    name = "build"

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        alive = list(cards)
        scripts: set[Card] = set()
        output = ""
        while True:
            if not alive:
                return []
            progress.say(f"ingest build: compiling {len(alive)} cards")
            result = card_check.command(COMMAND)
            if result.returncode == 0:
                return alive
            output = result.stdout + result.stderr
            named = blamed(output, alive) or blamed_for_tokens(output, alive)
            # Only a failure no file or token explains is bisected.
            for crate, message in (() if named else script_failures(output).items()):
                members = [c for c in alive if c.crate == crate and c not in named]
                mine = {c: message for c in mentioned(message, members)} or (
                    bisect(crate, members, message) if members else {}
                )
                named.update({c: f"error: {cause(m)}" for c, m in mine.items()})
                scripts.update(mine)
            if not named:
                break
            for card, error in named.items():
                report.reject(
                    card,
                    "build",
                    error,
                    "build:script" if card in scripts else bucket(error),
                )
                card.remove()
            alive = [c for c in alive if c not in named]
        failures = script_failures(output)
        error = (
            "error: " + cause(next(iter(failures.values())))
            if failures
            else card_check.first_error(output)
        )
        for card in alive:
            report.reject(card, "build", error, "build:unattributed")
            card.remove()
        return []


STEP = Build()
