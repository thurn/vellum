"""Step 7 of the landing rule: the card's spec moments play from both seats, and its
recordings pass the interface rules in one desktop and one phone window.

A draft's recordings are checked here, once, and never added to `data/client/corpus.txt`
(`client/corpus.py`): the `client-interface` family tests each corpus recording from each seat
in each window, so adding every draft's recordings would multiply what a change to shared client
code reruns.

1. `script`: the `script` checks of the cards, listed and run with the functions behind
   `python -m vellum_tools.ignite.script list script <card...>` and `run script <checks>`. They
   play each generated spec moment from both seats in a debug `vellum_cli` under the replay
   check and the rule invariants. A card with a failing check is rejected (bucket
   `script:<the failure, without the card's name>`), and so is one with no moment at all
   (`script:no-moments`).
2. `layout`: one pack of the remaining cards is recorded and inspected against the corpus's
   signatures, as `just client corpus --sweep` does, but only in the narrowest desktop window
   and the phone window (`WINDOWS`), where space is tightest. A card whose recording has a fault
   is rejected (bucket `layout:<rule>`), unless the fault is in how it looks or moves
   (`set_drafts.LOOKS`), which is the debt `ui`. Signatures missing from the corpus are ignored, since
   the corpus never names a draft. `just set check --moments` lists them from `found`. When recording or inspecting the pack fails, the cards are
   split in halves and swept again (`split_runs.py`), so only a card whose own sweep fails is
   rejected (`layout:crashed`). When the first card alone fails with the same error as the
   whole pack, the fault is in the sweep's setup, not in a card: for example a baseline snapshot
   that the inspector cannot read, whatever cards are selected. The step then stops, prints the
   error once and notes it as `ui_setup`. A lone card cannot establish that the
   inspector works for other cards, so a failed sweep also stops that run.
3. The report's notes hold, under `ui`, the moments played, the recordings and interface tests
   run, and the CPU-seconds the step's checks spent, its builds left out. The stages give
   CPU and elapsed milliseconds for the checks alone, including retries after crashes.

In a `--measure` run every card with at least one spec moment goes to `layout` except one
whose generation exhausted the decision budget. Its only check reports the stall.
"""

from __future__ import annotations

import json
import os
import re
import subprocess
import tempfile
import time
from collections.abc import Iterator, Sequence
from concurrent.futures import Future
from contextlib import ExitStack, contextmanager, nullcontext
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

from ... import card_check, paths
from ...client import corpus, pack
from ...client import cli as client_cli
from ...ignite import script
from ...split_runs import split
from .. import baseline_cache
from ..report import InfrastructureError

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report

# The narrowest desktop window and the phone window. All windows would cost about eight times
# as much.
WINDOWS = "1440x900,375x647"

# The debug `vellum_cli` that `script` checks run, built as the `engine-cli` product builds it
# (ignite/checks/rust.toml).
BUILD_CLI: list[str] = [
    "cargo",
    "build",
    "--locked",
    "--quiet",
    "--profile",
    "test",
    "-p",
    "vellum_cli_main",
    "-p",
    "vellum_cards",
    "-p",
    "vellum_workspace_hack",
    "-p",
    "vellum_card_build",
    "--lib",
    "--bin",
    "vellum_cli",
    "--bin",
    "vellum_scenario",
]

# The rule of the first excess fault the inspector reports for a test.
RULE: re.Pattern[str] = re.compile(r"fault\(s\), first (\S+) at ")


@dataclass(frozen=True)
class Result:
    outcome: str
    message: str = ""


@dataclass(frozen=True)
class Layout:
    sweep: corpus.Sweep
    recordings: int


@contextmanager
def target() -> Iterator[None]:
    """`script` finds `vellum_cli` in `CARGO_TARGET_DIR`: the run target `card_check.command`
    builds into."""
    wanted = paths.run_target_vars()
    saved = {key: os.environ.get(key) for key in wanted}
    os.environ.update(wanted)
    try:
        yield
    finally:
        for key, value in saved.items():
            if value is None:
                os.environ.pop(key, None)
            else:
                os.environ[key] = value


def build_cli() -> str:
    """Builds the debug `vellum_cli`. What went wrong, or `""`."""
    done = card_check.command(BUILD_CLI)
    if done.returncode:
        return card_check.first_error(done.stdout + done.stderr)
    return ""


def build_client() -> str:
    """Builds the client's recorder and inspector. What went wrong, or `""`."""
    if client_cli.scoped_build("client"):
        return "the client's recorder and inspector did not build"
    return ""


def build() -> str:
    """Builds the debug `vellum_cli`, and the client's recorder and inspector. What went wrong,
    or `""`."""
    return build_cli() or build_client()


_DEFAULT_BUILD = build


def _cli_present() -> bool:
    with target():
        return script.binary(paths.REPO).is_file()


def listed(slugs: list[str]) -> list[str]:
    """The `script` checks of the cards with these slugs."""
    if not slugs:
        return []
    with target():
        return [f"script:{check}" for check in script.moments(paths.REPO, slugs)]


def ran(checks: list[str]) -> dict[str, Result]:
    """The result of each check that reached a verdict."""
    with tempfile.TemporaryDirectory(prefix="ingest-ui-") as scratch:
        results = Path(scratch) / "results.jsonl"
        results.touch()
        with target():
            script.run_script(checks, paths.REPO, results)
        found: dict[str, Result] = {}
        for text in results.read_text().splitlines():
            line = json.loads(text)
            found[line["check"]] = Result(line["outcome"], line.get("message", ""))
        return found


def _build_baseline(temp: Path, diagnostics: baseline_cache.Diagnostics) -> Path | str:
    with diagnostics.measure("compile"):
        failed = client_cli.scoped_build("client")
    if failed:
        return "the client's recorder and inspector did not build"
    inspector = client_cli.program("client")
    recorder = client_cli.program("record")
    try:
        return corpus.baseline(
            inspector, recorder, temp, keep_local=True, measure=diagnostics.measure
        )
    except subprocess.CalledProcessError as error:
        return f"{Path(str(error.cmd[0])).name} exited {error.returncode}"
    except (OSError, ValueError) as error:
        return str(error)


def baseline(
    resources: ExitStack[None], diagnostics: baseline_cache.Diagnostics | None = None
) -> Path | str:
    """Returns a private clean corpus baseline snapshot, reusing a cached snapshot when
    proven clean inputs match or building the clean client recorder and inspector otherwise.
    Keeps the snapshot until `resources` closes, and returns the error when setup fails.
    """
    try:
        temp = Path(
            resources.enter_context(
                tempfile.TemporaryDirectory(prefix="ingest-baseline-")
            )
        )
    except OSError as error:
        return str(error)
    stats = diagnostics or baseline_cache.Diagnostics()
    return baseline_cache.get_or_create(
        temp, lambda path: _build_baseline(path, stats), stats
    )


def timed_baseline(
    resources: ExitStack[None], diagnostics: baseline_cache.Diagnostics
) -> tuple[Path | str, float]:
    """Runs `baseline` and returns `(snapshot_or_error, elapsed_seconds)`."""
    started = time.monotonic()
    return baseline(resources, diagnostics), round(time.monotonic() - started, 1)


def finish_baseline(
    resources: ExitStack[None],
    stats: baseline_cache.Diagnostics,
    future: Future[tuple[Path | str, float]] | None,
    report: Report,
    chosen_names: Sequence[str],
    saving: Future[None] | None = None,
) -> Path:
    """Completes clean baseline acquisition, records diagnostics and timing on `report`,
    joins any overlapping draft save, and raises `InfrastructureError` on setup failure.
    """
    result, elapsed = (
        future.result() if future is not None else timed_baseline(resources, stats)
    )
    seconds = report.notes.setdefault("seconds", {})
    assert isinstance(seconds, dict)
    seconds["baseline"] = round(seconds.get("baseline", 0.0) + elapsed, 1)
    report.note("baseline", stats.packet())
    if saving is not None:
        saving.result()
    if isinstance(result, str):
        for name in chosen_names:
            report.add(name)
        report.note("ui_setup", result)
        error = InfrastructureError("ui", "ui:setup", result)
        report.fail_infrastructure(error)
        raise error
    return result


def swept(
    names: list[str],
    signatures: Path | None = None,
    measure: corpus.Measure = nullcontext,
) -> Layout:
    """The interface sweep of one pack of the named cards in `WINDOWS`, against
    `signatures` or a fresh baseline snapshot."""
    inspector = client_cli.program("client")
    recorder = client_cli.program("record")
    with tempfile.TemporaryDirectory(prefix="ingest-ui-") as temp:
        against = (
            signatures
            if signatures is not None
            else corpus.baseline(inspector, recorder, Path(temp), keep_local=True)
        )
        with measure("recording"):
            selected = pack.record(recorder, "--cards", *sorted(names))
        with measure("inspection"):
            done = corpus.inspect(
                inspector,
                selected,
                "--against",
                str(against),
                "--windows",
                WINDOWS,
            )
            body = corpus.output(done, (0, 1))
            try:
                sweep = corpus.Sweep(**json.loads(body))
            except (ValueError, TypeError) as error:
                raise ValueError(f"malformed inspector output: {error}") from error
            recordings = sweep.recordings
            if recordings is None:
                # Older inspectors only returned the number of tests.
                recordings = len({e.name for e in pack.read(selected.read_bytes())})
            elif type(recordings) is not int:
                raise ValueError("malformed inspector recording count")
        return Layout(sweep, recordings)


def owner(check: str) -> str:
    """The card slug a check or test is named for: `script:island/play/yours` and
    `client:island/play/yours/1440x900: ...` are Island's."""
    name = check.split(":", 1)[1] if check.startswith(("script:", "client:")) else check
    return name.split("/", 1)[0]


def script_bucket(message: str, card: Card) -> str:
    """`script:` and the failure's first line, without the card's name or slug, so cards
    failing in the same way share a bucket."""
    first = (message.strip().splitlines() or ["failed"])[0]
    for spelled in (card.name, script.slug(card.name)):
        first = first.replace(spelled, "<card>")
    return f"script:{first.strip()}"


def layout_rule(fault: str) -> str:
    """The rule a fault line names, `error` for a test that could not run."""
    found = RULE.search(fault)
    return found.group(1) if found else "error"


def cpu_seconds() -> float:
    """The CPU time this process and the children it has waited for have spent."""
    t = os.times()
    return t.user + t.system + t.children_user + t.children_system


class Timings:
    """One UI run. Integer milliseconds add across shards without rounding short stages away."""

    def __init__(self) -> None:
        self.stages: dict[str, dict[str, int]] = {
            name: {"cpu_ms": 0, "elapsed_ms": 0}
            for name in ("listing", "script", "recording", "inspection")
        }

    @contextmanager
    def measure(self, stage: str) -> Iterator[None]:
        cost = self.stages[stage]
        start = time.monotonic()
        cpu = cpu_seconds()
        try:
            yield
        finally:
            # A failed attempt still spent time before the sweep split the pack.
            cost["cpu_ms"] += round((cpu_seconds() - cpu) * 1000)
            cost["elapsed_ms"] += round((time.monotonic() - start) * 1000)


class Ui:
    name = "ui"

    def __init__(
        self, baseline: Path | None = None, *, cli_built: bool = False
    ) -> None:
        self.baseline = baseline
        self.cli_built = cli_built
        # What the last run's interface sweep found, for a caller that wants its new moments.
        self.found: Layout | None = None

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        if not cards:
            return []
        error = (
            build_client()
            if build is _DEFAULT_BUILD and self.cli_built and _cli_present()
            else build()
        )
        if error:
            raise InfrastructureError(self.name, "ui:build", error)
        started = cpu_seconds()
        timings = Timings()
        failed: set[str] = set()
        moments, unrecordable = self.scripted(cards, report, failed, timings)
        rest = (
            [c for c in cards if c.name not in unrecordable]
            if measure
            else [c for c in cards if c.name not in failed]
        )
        layout = self.found = (
            self.layout(rest, report, failed, timings) if rest else None
        )
        report.note(
            "ui",
            {
                "moments": moments,
                "stages": timings.stages,
                "recordings": layout.recordings if layout else 0,
                "tests": layout.sweep.tests if layout else 0,
                "cpu_seconds": round(cpu_seconds() - started, 1),
            },
        )
        return [c for c in cards if c.name not in failed]

    @staticmethod
    def scripted(
        cards: list[Card], report: Report, failed: set[str], timings: Timings
    ) -> tuple[int, set[str]]:
        """Runs the cards' `script` checks, rejecting each card that fails one or has none.
        Returns the number of checks run and the names of cards that cannot be recorded.
        """
        by_slug = {script.slug(c.name): c for c in cards}
        try:
            with timings.measure("listing"):
                checks = listed(list(by_slug))
        except (
            RuntimeError,
            ValueError,
            OSError,
            subprocess.CalledProcessError,
        ) as error:
            raise InfrastructureError(Ui.name, "script:listing", str(error)) from error
        try:
            results: dict[str, Result] = {}
            if checks:
                with timings.measure("script"):
                    results = ran(checks)
        except (
            RuntimeError,
            ValueError,
            OSError,
            subprocess.CalledProcessError,
        ) as error:
            raise InfrastructureError(
                Ui.name, "script:incomplete", str(error)
            ) from error
        incomplete = [
            check
            for check in checks
            if check not in results or results[check].outcome not in ("pass", "fail")
        ]
        if incomplete:
            raise InfrastructureError(
                Ui.name,
                "script:incomplete",
                f"{len(incomplete)} script check(s) reached no verdict, first {incomplete[0]}",
            )
        found: dict[str, dict[str, list[str]]] = {slug: {} for slug in by_slug}
        for check in checks:
            result = results[check]
            if result.outcome == "pass":
                continue
            card = by_slug.get(owner(check))
            if card is None:
                continue
            bucket = script_bucket(result.message, card)
            found[script.slug(card.name)].setdefault(bucket, []).append(
                f"{check}: {result.message}"
            )
        listed_slugs = {owner(check) for check in checks}
        unrecordable: set[str] = set()
        for slug, card in by_slug.items():
            if slug not in listed_slugs:
                report.reject(card, "ui", "no spec moment", "script:no-moments")
                failed.add(card.name)
                unrecordable.add(card.name)
            # specs-check gives a terminal stall a failing check of its own. It has
            # no moments to record, and requesting a pack would play the loop again.
            if "script:decisionsPerTurn" in found[slug]:
                unrecordable.add(card.name)
            for bucket, lines in found[slug].items():
                report.reject(card, "ui", "\n".join(lines), bucket)
                failed.add(card.name)
        return len(checks), unrecordable

    def layout(
        self, cards: list[Card], report: Report, failed: set[str], timings: Timings
    ) -> Layout | None:
        """Records and inspects the cards' recordings, rejecting each card with a fault.
        A fault no card can be found for rejects every card of its sweep."""

        def sweep(group: list[Card]) -> Layout | str:
            try:
                return swept([c.name for c in group], self.baseline, timings.measure)
            except subprocess.CalledProcessError as error:
                # Its text lists the command's arguments, the card names among them, which
                # would keep the errors of two groups from comparing equal.
                return f"{Path(str(error.cmd[0])).name} exited {error.returncode}"
            except (OSError, ValueError) as error:
                return str(error)

        whole = sweep(cards)
        if not isinstance(whole, str):
            found = split(cards, lambda _: whole)
        else:
            alone = whole if len(cards) == 1 else sweep(cards[:1])
            if alone == whole:
                report.note("ui_setup", whole)
                raise InfrastructureError(self.name, "ui:setup", whole)
            # The first card has had its own sweep, so only the others are split.
            found = split(cards[1:], sweep)
            if isinstance(alone, str):
                found.crashed.insert(0, (cards[0], alone))
            else:
                found.finished.insert(0, (cards[:1], alone))
        if found.failed:
            error = found.failed[0][1]
            report.note("ui_setup", error)
            raise InfrastructureError(self.name, "ui:setup", error)
        for card, error in found.crashed:
            report.reject(card, "ui", error, "layout:crashed")
            failed.add(card.name)
        for group, result in found.finished:
            if result.recordings <= 0 or result.sweep.tests <= 0:
                raise InfrastructureError(
                    self.name,
                    "layout:incomplete",
                    f"inspector ran {result.sweep.tests} tests for {result.recordings} recording(s)",
                )
            Ui.faulted(group, result, report, failed)
        if not found.finished:
            return None
        return Layout(
            corpus.Sweep(
                [m for _, r in found.finished for m in r.sweep.missing],
                [f for _, r in found.finished for f in r.sweep.faults],
                sum(r.sweep.tests for _, r in found.finished),
            ),
            sum(r.recordings for _, r in found.finished),
        )

    @staticmethod
    def faulted(
        cards: list[Card], result: Layout, report: Report, failed: set[str]
    ) -> None:
        """Rejects each of the swept cards that the sweep found a fault in."""
        by_slug = {script.slug(c.name): c for c in cards}
        found: dict[str, dict[str, list[str]]] = {}
        for fault in result.sweep.faults:
            slug = owner(fault)
            if slug not in by_slug:
                raise InfrastructureError(Ui.name, "layout:unowned", fault)
            bucket = f"layout:{layout_rule(fault)}"
            found.setdefault(slug, {}).setdefault(bucket, []).append(fault)
        for slug, buckets in found.items():
            for bucket, lines in buckets.items():
                report.reject(by_slug[slug], "ui", "\n".join(lines[:20]), bucket)
                failed.add(by_slug[slug].name)


STEP = Ui()
