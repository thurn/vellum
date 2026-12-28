"""Step 1 of the landing rule: the card file compiles.

It builds `vellum_scenario` (and `vellum_cli`) using `paths.CLI_BUILD`'s `--profile test`
package selection and `--lib` flag, so it shares Cargo units with `engine-scenario`, `engine-cli` and the test
builds instead of compiling a second copy in the `dev` profile. In the `test` profile,
`vellum_cards` enables its `scenarios` feature through its own dev-dependency. A
compile error names its file: the card of that file is rejected, its file deleted and the binary
built again. The build runs with `--keep-going`, so one round reports the errors of every card
crate that can build independently. Each retry removes the drafts with attributable errors.
If no draft explains the failure, the step stops with `build:unattributed` because later steps
cannot run.
The later steps that need `vellum_scenario` run the binary built here (`COMMAND_RUN`). A
`cargo run` of their own would select other packages, so other features, and compile every
card crate and the engine again.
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
import time
from typing import TYPE_CHECKING

from ... import card_check, paths, progress
from ..report import InfrastructureError

if TYPE_CHECKING:
    from subprocess import CompletedProcess

    from ..driver import Card
    from ..report import Report

# Built with the same `--profile test`, package selection and `--lib` flag as `paths.CLI_BUILD`
# (and `engine-scenario`) so Cargo reuses their units, plus `--keep-going` so one round reports
# errors from every independent card crate.
COMMAND: list[str] = ["cargo", "build", "--keep-going", *paths.CLI_BUILD[2:]]
# Fast set checks end after scenario play. Keep the engine-scenario product's
# package selection and profile so Cargo can share its libraries with a full check.
SCENARIO_COMMAND: list[str] = [
    *COMMAND[: COMMAND.index("--bin")],
    "--bin",
    "vellum_scenario",
]

# Runs the compiled binary directly; its arguments follow. Calling `cargo run` here would pass
# a single `-p` without `--lib` and recompile under a different fingerprint.
COMMAND_RUN: list[str] = [card_check.SCENARIO]

# Where rustc says an error is: `  --> cards/cards_1993/lea/bad_card.rs:4:9`.
LOCATION: re.Pattern[str] = re.compile(r"^\s*--> (\S+?\.rs):\d+")
# rustc's error code: `error[E0425]: cannot find value ...`.
CODE: re.Pattern[str] = re.compile(r"^error\[(E\d+)\]")
# Cargo's custom build failure header names the package that ran the script.
SCRIPT: re.Pattern[str] = re.compile(r"failed to run custom build command for `(\S+) ")
HIDDEN = ".hidden"


def blamed(output: str, cards: list[Card]) -> dict[Card, str]:
    """The cards among `cards` whose file an error of `output` names, each with that error's
    first line."""
    found: dict[Card, str] = {}
    error: str | None = None
    by_path = {
        f"{card.crate}/{card.path.parent.name}/{card.path.name}": card for card in cards
    }
    for line in output.splitlines():
        if line.startswith("error"):
            error = None if SCRIPT.match(line.removeprefix("error: ")) else line.strip()
        elif line.startswith("warning"):
            error = None
        elif error is not None and (where := LOCATION.match(line)) is not None:
            named = where.group(1).replace("\\", "/").rsplit("/", 3)
            if (card := by_path.get("/".join(named[-3:]))) is not None:
                found.setdefault(card, error)
    return found


# The build script's panic for a token whose printings differ and that no card chooses.
TOKEN_PRINTINGS: re.Pattern[str] = re.compile(
    r"(printed::token::([A-Z0-9_]+): the store's printings of .* differ)"
)
# This panic names the using file, but other files can supply the conflicting printings.
TOKEN_CONFLICT: re.Pattern[str] = re.compile(
    r"printed::token::[A-Z0-9_]+: the printings of .* differ"
)


def uses_token(card: Card, constant: str) -> bool:
    """Whether the card's file spells the token `constant`, as `printed::token::SPIRIT_TOKEN`
    or as `Token::SpiritToken`."""
    camel = "".join(part.capitalize() for part in constant.split("_"))
    try:
        source = card.path.read_text(encoding="utf-8")
    except OSError:
        return False
    return (
        re.search(rf"\b(?:printed::token::{constant}|Token::{camel})\b", source)
        is not None
    )


def blamed_for_tokens(output: str, cards: list[Card]) -> dict[Card, str]:
    """The cards among `cards` that use a token that `output` says has differing printings,
    each with that panic's message."""
    found: dict[Card, str] = {}
    for message, constant in TOKEN_PRINTINGS.findall(output):
        for card in cards:
            if card not in found and uses_token(card, constant):
                found[card] = message
    return found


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


def compile_cards(
    report: Report,
    count: int,
    crate: str | None = None,
    *,
    command: list[str] = COMMAND,
) -> CompletedProcess[str]:
    args = (
        command
        if crate is None
        else ["cargo", "build", "--quiet", "--profile", "test", "-p", crate]
    )
    start = time.monotonic()
    result = card_check.command(args)
    report.build_attempt(crate, count, result.returncode, time.monotonic() - start)
    return result


def bisect(
    crate: str, cards: list[Card], message: str, report: Report
) -> dict[Card, str]:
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

    def probe(shown: list[Card]) -> str | None:
        show(shown)
        result = compile_cards(report, len(shown), crate)
        return script_failures(result.stdout + result.stderr).get(crate)

    def culprits(group: list[Card], message: str) -> dict[Card, str]:
        if len(group) == 1:
            return {group[0]: message}
        progress.say(f"ingest build: bisecting {crate}, {len(group)} cards")
        middle = len(group) // 2
        found: dict[Card, str] = {}
        for half in (group[:middle], group[middle:]):
            if (failure := probe(half)) is not None:
                found.update(culprits(half, failure))
        return found or dict.fromkeys(group, message)

    try:
        if probe([]) is not None:
            return {}  # The crate fails with none of the cards, so no card is to blame.
        return culprits(cards, message)
    finally:
        show(cards)


def bucket(error: str) -> str:
    if TOKEN_PRINTINGS.search(error):
        return "build:token-printings"
    code = CODE.match(error)
    return f"build:{code.group(1) if code else 'error'}"


def diagnostics(
    output: str, failures: dict[str, str], cards: list[Card], report: Report
) -> dict[Card, tuple[str, str]]:
    """Prefer a rustc file error, then a token error, then a script error within each crate."""
    direct = blamed(output, cards)
    named = {card: (error, bucket(error)) for card, error in direct.items()}
    direct_crates = {card.crate for card in direct}
    members: dict[str, list[Card]] = {}
    for card in cards:
        members.setdefault(card.crate, []).append(card)

    pending: list[tuple[str, str, list[Card], list[Card]]] = []
    for crate, message in failures.items():
        group = members.get(crate)
        if not group or crate in direct_crates:
            continue
        tokens = blamed_for_tokens(message, group)
        if tokens:
            named.update(
                {card: (error, bucket(error)) for card, error in tokens.items()}
            )
            continue
        hits = mentioned(message, group)
        # A token conflict reported at one file can depend on printings from other files.
        if len(hits) == 1 and not TOKEN_CONFLICT.search(message):
            named[hits[0]] = (f"error: {cause(message)}", "build:script")
        else:
            pending.append((crate, message, group, hits))
    if named:
        return named

    # Older token panics may have no Cargo package header. They can only identify a
    # crate when a single crate is under consideration.
    if not failures and len(members) == 1:
        tokens = blamed_for_tokens(output, cards)
        return {card: (error, bucket(error)) for card, error in tokens.items()}

    # Retry after removing the cards already identified before probing any interactions.
    for crate, message, group, hits in pending:
        found = dict.fromkeys(hits, message) or bisect(crate, group, message, report)
        named.update(
            {
                card: (f"error: {cause(detail)}", "build:script")
                for card, detail in found.items()
            }
        )
    return named


def ensure() -> None:
    """Brings `COMMAND_RUN`'s binary up to date for a run that reused this step's result:
    the checkpoint keeps the result, not the binary. Cargo compiles nothing when it is
    current. It is no attempt of the step, so the report's `build_attempts` omits it."""
    result = card_check.command(COMMAND)
    if result.returncode != 0:
        error = card_check.first_error(result.stdout + result.stderr)
        raise InfrastructureError(Build.name, "build:unattributed", error)


class Build:
    name = "build"

    def __init__(self, command: list[str] = COMMAND) -> None:
        self.command = command

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        alive = list(cards)
        while alive:
            progress.say(f"ingest build: compiling {len(alive)} cards")
            result = compile_cards(report, len(alive), command=self.command)
            if result.returncode == 0:
                return alive
            output = result.stdout + result.stderr
            failures = script_failures(output)
            named = diagnostics(output, failures, alive, report)
            if not named:
                error = (
                    "error: " + cause(next(iter(failures.values())))
                    if failures
                    else card_check.first_error(output)
                )
                raise InfrastructureError(self.name, "build:unattributed", error)
            for card in alive:
                if card in named:
                    detail, reason = named[card]
                    report.reject(card, "build", detail, reason)
                    card.remove()
            alive = [c for c in alive if c not in named]
        return []


STEP = Build()
SCENARIO_STEP = Build(SCENARIO_COMMAND)
