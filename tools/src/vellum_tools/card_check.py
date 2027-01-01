"""`card check <name>`: whether a card works, in steps.

The steps run in order, each through the command that already does it, and the first failure
stops the rest, except that a `render` failure lets the Vellum steps run, so that one run
reports both, and only skips the oracles:

1. `build`: the card files compile, into the `vellum_scenario` binary that the later steps run.
   It is the `test`-profile build (`paths.CLI_BUILD`) that `just set check`, the oracle step and
   the landing checks use. A `cargo run` of its own would compile the engine and every card
   crate again in the `dev` profile, and leave its binary where theirs was.
2. `render`: the rules text the card's definition renders to against its Oracle text in the
   card store, normalized (render_diff.py). A difference fails the step and prints the
   paragraphs that differ, since a definition that reads differently from the card most often
   does something different, unless the check allows the difference (card_text.py).
3. `tests`: the set crate's tests in the card's own module, if its file has any. A file with
   none builds no test program.
4. `vellum`: the card's scenarios in Vellum's strict runner, `vellum_scenario run --card`: the
   hand-written ones of its file and the rules library's, and the ones generated for it (K3).
   It also fails a scenario that names another handwritten card without declaring it in
   `Scenario::interaction` (`vellum_cards::scenario_names`).
5. `generated`: mutation coverage from generated scenarios alone. A file with no
   scenarios of its own must have generated scenarios that kill every mutant.
6. `oracles`: the same scenarios in XMage and Forge, `vl oracle <name> --no-sim`, which holds
   the oracle lock and applies data/oracle-divergences.json, data/oracle-unconfirmed.json and
   data/oracle-exporter-gaps.json.
   A card without scenarios of its own must have a generated scenario that passes in at
   least one oracle. `--no-oracles` skips the oracle step for a fast loop.

Each step prints one line, its name, `pass`, `fail` or `skip`, and what it found; a failure
then prints the command's output. The command exits 1 when a step fails.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import tempfile
from collections.abc import Callable, Iterator
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from . import (
    card,
    card_store,
    card_text,
    paths,
    render_diff,
    set_groups,
    store_cards,
    system,
)

Json = card_store.Json

# The binary that `paths.CLI_BUILD` builds.
SCENARIO: str = str(system.exe(paths.RUN_TARGET / "debug" / "vellum_scenario"))
# What makes a card file have tests of its own: a test attribute, or a module or file that it
# takes from elsewhere and that may hold one.
TESTS: re.Pattern[str] = re.compile(
    r"#\[[^\]]*\btest\b|^\s*(?:pub\s+)?mod\s+\w+\s*;|include!", re.MULTILINE
)


@dataclass(frozen=True)
class Card:
    """What the steps need to know of the card being checked."""

    name: str
    # Its set crate, e.g. `cards_1993`.
    crate: str
    # The path of its module in that crate, e.g. `lea::counterspell`; None for a card complete
    # from the store, which has no file.
    module: str | None
    # Its faces' Oracle text, from the card store.
    oracle: tuple[render_diff.Face, ...] = ()
    # Whether its rendered text must be its Oracle text exactly (`card_text.needs_exact_text`).
    exact: bool = False
    # Whether its file may hold tests (`TESTS`).
    tested: bool = True
    # Its file as `data/token-stack-differences.txt` writes it, `<crate>/<set>/<card>`.
    listed_as: str | None = None


@dataclass(frozen=True)
class Outcome:
    status: str  # "pass", "fail" or "skip"
    said: str
    # The command's output, printed when the step fails.
    output: str = ""


def command(
    args: list[str],
    cwd: Path = paths.ENGINE,
    env: dict[str, str] | None = None,
    on_line: Callable[[str], None] | None = None,
) -> subprocess.CompletedProcess[str]:
    """Runs a step's command with the binaries' target directory and the variables in `env`,
    capturing what it says. Calls `on_line`, if given, with each line of its standard output as
    the command writes it."""
    full_env = {**paths.run_env(), **(env or {})}
    if on_line is None:
        return subprocess.run(
            args,
            cwd=cwd,
            env=full_env,
            capture_output=True,
            text=True,
            check=False,
        )
    # Standard error goes to a file, since a pipe that nobody reads until the end can fill and
    # block the command.
    with tempfile.TemporaryFile("w+", encoding="utf-8") as errors:
        with subprocess.Popen(
            args,
            cwd=cwd,
            env=full_env,
            stdout=subprocess.PIPE,
            stderr=errors,
            text=True,
        ) as process:
            output = process.stdout
            assert output is not None
            lines: list[str] = []
            for line in output:
                lines.append(line)
                on_line(line.rstrip("\n"))
        errors.seek(0)
        return subprocess.CompletedProcess(
            args, process.returncode, "".join(lines), errors.read()
        )


def first_error(output: str) -> str:
    """The line of `output` that says what went wrong: rustc's first error, else its last
    line."""
    lines = [line.strip() for line in output.splitlines() if line.strip()]
    errors = [line for line in lines if line.startswith("error")]
    return (errors or lines or ["no output"])[0 if errors else -1]


def build() -> Outcome:
    result = command(paths.CLI_BUILD)
    output = result.stdout + result.stderr
    if result.returncode != 0:
        return Outcome("fail", first_error(output), output)
    return Outcome("pass", "vellum_scenario, in the test profile")


def tests(target: Card) -> Outcome:
    if target.module is None:
        return Outcome("skip", "no file, so no tests of its own")
    if not target.tested:
        return Outcome("pass", f"none in {target.module}")
    result = command(
        [
            "cargo",
            "test",
            "--quiet",
            "-p",
            target.crate,
            "--features",
            "scenarios",
            "--lib",
            "--",
            f"{target.module}::",
        ]
    )
    output = result.stdout + result.stderr
    if result.returncode != 0:
        return Outcome("fail", first_error(output), output)
    passed = sum(
        int(line.split()[3])
        for line in output.splitlines()
        if line.startswith("test result: ok.")
    )
    return Outcome("pass", f"{passed} passed" if passed else f"none in {target.module}")


def scenario_command(action: str, target: Card) -> subprocess.CompletedProcess[str]:
    return command([SCENARIO, action, "--card", target.name])


def vellum(target: Card) -> Outcome:
    result = scenario_command("run", target)
    output = result.stdout + result.stderr
    lines = output.strip().splitlines()
    summary = lines[-1] if lines else "no output"
    if result.returncode != 0:
        failures = [line for line in lines if line.startswith("fail ")]
        return Outcome("fail", failures[0] if failures else summary, output)
    if summary.startswith("0 hand-written, 0 generated"):
        return Outcome("fail", "no scenarios", output)
    differs = paired(target)
    if differs is not None:
        return Outcome("fail", differs.splitlines()[0], differs)
    return Outcome("pass", summary)


def paired(target: Card) -> str | None:
    """What is wrong with the card's paired games (`vellum_scenario pairs`), given whether
    `data/token-stack-differences.txt` names it, as its `card-scenarios` check judges them.
    """
    result = command([SCENARIO, "pairs", "--json", target.name])
    try:
        differs = json.loads(result.stdout)[0]["differs"]
    except (ValueError, LookupError):
        return f"paired games did not run: {first_error(result.stdout + result.stderr)}"
    from .ignite import card_scenarios

    name = target.listed_as
    known = card_scenarios.known_differences(paths.REPO)
    return card_scenarios.ledger_problem(name or target.name, name in known, differs)


def generated(target: Card) -> tuple[Outcome, bool]:
    """Reports kills from generated scenarios and whether the card relies on them."""
    result = scenario_command("generated", target)
    if result.returncode != 0:
        output = result.stdout + result.stderr
        return Outcome("fail", first_error(output), output), False
    report = cast(Json, json.loads(result.stdout))
    mutants = cast(int, report["mutants"])
    survivors = cast(list[str], report["survivors"])
    count = cast(int, report["generated"])
    requires_generated = report["written"] == 0
    eligible = count > 0 and not survivors
    if not count:
        decision = "no generated scenarios"
    elif survivors:
        decision = "needs hand-written scenarios"
    else:
        decision = "eligible for generated-only coverage pending oracle checks"
    # The generated scenarios `vellum_scenario dump` exports to the oracles: the hand-written
    # ones and these together kill every mutant the generated ones kill.
    exported = cast(int, report["exported"])
    said = (
        f"{mutants - len(survivors)}/{mutants} mutants killed, "
        f"{exported} of {count} generated scenarios exported, {report['cut']} answers cut, "
        f"{decision}"
    )
    if survivors:
        said += f"; survivors: {'; '.join(survivors)}"
    if unmutated := cast(list[str], report.get("unmutated", [])):
        # Nodes no mutant changes (`unmutated` in the mutation check): information for a
        # hand-written card, which its own scenarios cover; `just card ingest` rejects a draft
        # with any.
        said += f"; {len(unmutated)} nodes without a mutant"
    blind = cast(list[str], report.get("blind", []))
    if blind:
        # Listed in the mutation check's `ORACLE_BLIND`: killed only where XMage and Forge
        # never look, so the oracle step cannot confirm these parts of the definition.
        said += f"; unconfirmed by oracles: {'; '.join(blind)}"
    return (
        Outcome("fail" if requires_generated and not eligible else "pass", said),
        requires_generated,
    )


def oracle_counts(engine: str, result: Json) -> str:
    """One oracle's counts and each unsupported scenario's reason: `xmage: 3 pass, 1
    unsupported (no exporter for ...)`."""
    counts = [
        f"{result[status]} {status}"
        for status in ("pass", "fail", "allowlisted", "unsupported")
        if result.get(status)
    ]
    reasons = sorted(
        {
            str(s["reason"])
            for s in cast(list[Json], result.get("scenarios", []))
            if s.get("status") == "unsupported"
        }
    )
    why = f" ({'; '.join(reasons)})" if reasons else ""
    return f"{engine}: {', '.join(counts) or 'no scenarios'}{why}"


def oracle_summary(stdout: str) -> Json | None:
    """The summary `vl oracle` printed: the JSON object it prints last, from its first line to
    the end; None when it printed none."""
    start = stdout.find("\n{")
    text = stdout[start + 1 :] if start >= 0 else stdout
    try:
        return cast(Json, json.loads(text)) if text.startswith("{") else None
    except json.JSONDecodeError:
        return None


def oracles(target: Card, requires_generated: bool) -> Outcome:
    result = command(
        [sys.executable, "-m", "vellum_tools.cli", "oracle", target.name, "--no-sim"],
        paths.REPO,
    )
    output = result.stdout + result.stderr
    summary = oracle_summary(result.stdout)
    if summary is None:
        return Outcome("fail", first_error(output), output)
    said = "; ".join(
        oracle_counts(engine, cast(Json, summary[engine]))
        for engine in ("xmage", "forge")
        if engine in summary
    )
    if result.returncode != 0:
        return Outcome("fail", said, output)
    generated_passes = sum(
        cast(int, cast(Json, summary[engine]).get("generated_pass", 0))
        for engine in ("xmage", "forge")
        if engine in summary
    )
    if not generated_passes:
        said = f"no generated scenario passed either oracle; {said}"
        if requires_generated:
            return Outcome("fail", said, output)
    else:
        checks = "check" if generated_passes == 1 else "checks"
        said += f"; generated scenarios passed {generated_passes} oracle {checks}"
    return Outcome("pass", said)


def render(target: Card) -> Outcome:
    found = render_diff.parse(command([SCENARIO, "render", "--json", target.name]))
    if isinstance(found, str):
        return Outcome("fail", first_error(found), found)
    if len(found) != 1:
        return Outcome("fail", f"rendered {len(found)} cards, not one")
    diff = render_diff.compare(target.name, list(target.oracle), found[0][1])
    if why := card_text.accepted(target.name, diff, target.exact):
        return Outcome("pass", why)
    if diff.matches:
        return Outcome("pass", "matches its Oracle text")
    return Outcome(
        "fail",
        f"{len(diff.lines)} {'paragraph differs' if len(diff.lines) == 1 else 'paragraphs differ'}"
        " from its Oracle text",
        "\n".join(diff.lines),
    )


def steps(target: Card, no_oracles: bool) -> Iterator[tuple[str, Outcome]]:
    """Run one step at a time so a failure can stop the check. `render` comes before the
    slow steps, since it is quick and needs only the build."""
    yield "build", build()
    text = render(target)
    yield "render", text
    yield "tests", tests(target)
    yield "vellum", vellum(target)
    report, requires_generated = generated(target)
    yield "generated", report
    if no_oracles:
        yield "oracles", Outcome("skip", "--no-oracles")
    elif text.status == "fail":
        yield "oracles", Outcome("skip", "render failed")
    else:
        yield "oracles", oracles(target, requires_generated)


def check(target: Card, no_oracles: bool) -> int:
    """Runs the steps on `target`, printing a line for each, until one other than `render`
    fails."""
    failed: list[str] = []
    for name, outcome in steps(target, no_oracles):
        print(f"{name}: {outcome.status}: {outcome.said}", flush=True)
        if outcome.status == "fail":
            if outcome.output.strip():
                print(outcome.output.rstrip())
            failed.append(name)
            if name != "render":
                break
        if name == "oracles" and outcome.status == "pass":
            from . import oracle_discovery

            oracle_discovery.card_diagnostics(target.name)
    if failed:
        print(f"card check: {target.name} failed at {', '.join(failed)}")
        return 1
    print(f"card check: {target.name} passed")
    return 0


def run(args: argparse.Namespace, sources: card.Sources = card.Sources()) -> int:
    with card_store.Store(sources.store) as store:
        found = card.find(args.name, store)
    if isinstance(found, str):
        print(f"card: {found}", file=sys.stderr)
        return 1
    name = str(found["name"])
    groups = set_groups.SetGroups()
    path = groups.card_path(found, sources.cards)
    if path.is_file():
        module: str | None = f"{path.parent.name}::{path.stem}"
    elif store_cards.complete(found) is not None:
        module = None
    else:
        print(
            f'card check: {name} has no file; `just card new "{name}"` starts one',
            file=sys.stderr,
        )
        return 1
    oracle = tuple(render_diff.oracle_faces(found))
    exact = module is not None and card_text.needs_exact_text(path)
    tested = module is not None and bool(TESTS.search(path.read_text(encoding="utf-8")))
    listed_as = (
        path.relative_to(sources.cards).with_suffix("").as_posix() if module else None
    )
    target = Card(
        name, groups.group_of(found), module, oracle, exact, tested, listed_as
    )
    return check(target, args.no_oracles)


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser(
        "check",
        help="build the card's set crate and play its scenarios in Vellum, XMage and Forge",
    )
    p.add_argument("name", help="the card's name or slug, e.g. 'Lightning Bolt'")
    p.add_argument(
        "--no-oracles",
        action="store_true",
        help="skip XMage and Forge, for a fast loop",
    )
    p.set_defaults(func=run)
