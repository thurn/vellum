"""One immutable manifest per key. A stage names its predecessor's complete result.
Only a continuous prefix can be restored, even after a crash while replacing a suffix.
"""

from __future__ import annotations

import re
import uuid
from collections.abc import Iterator, Sequence
from contextlib import contextmanager
from dataclasses import asdict
from pathlib import Path
from typing import TYPE_CHECKING

from .. import card, draft, paths, set_groups, system
from . import checkpoint_inputs as inputs
from . import marker, selection as selecting
from .checkpoint_files import Files, read, safe, save
from .report import InfrastructureError, Report, summary_path

if TYPE_CHECKING:
    from .driver import Card
    from .selection import Selection


def lock(path: Path) -> Path:
    if safe(path).exists() and (not path.is_file() or path.stat().st_nlink != 1):
        raise ValueError(f"unsafe checkpoint lock: {path}")
    return path


def validate_key(key: str) -> None:
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_-]{0,79}", key):
        raise ValueError("invalid --checkpoint key")


@contextmanager
def session(
    key: str, names: list[str], sources: card.Sources, report: Report
) -> Iterator[Checkpoint]:
    validate_key(key)
    base = safe(paths.cache_root() / "phase" / "checkpoints")
    directory = safe(base / ("key-" + key))
    directory.mkdir(parents=True, exist_ok=True)
    tree = inputs.digest(str(paths.REPO))
    with (
        system.file_lock(lock(base / f"tree-{tree}.lock"), timeout=0),
        system.file_lock(lock(directory / "writer.lock"), timeout=0),
    ):
        identity = directory / "selection.json"
        selection: dict[str, object] = {"key": key, "names": names}
        if safe(identity).exists():
            if read(identity) != selection:
                raise ValueError(
                    "checkpoint key already belongs to a different manifest"
                )
        else:
            if any(path.name != "writer.lock" for path in directory.iterdir()):
                raise ValueError("checkpoint has no selection")
            save(identity, selection)
        checkpoint = Checkpoint(directory, sources, report, selection)
        try:
            yield checkpoint
        finally:
            if checkpoint.files.entries or checkpoint.files.journal.exists():
                checkpoint.files.finish(set())


def destination(key: str, requested: Path | None) -> Path:
    root = paths.cache_root() / "phase"
    path = requested or root / f"ingest-{key}-{uuid.uuid4().hex}.json"
    if safe(path).absolute().is_relative_to(
        (root / "checkpoints").absolute()
    ) or path.absolute().is_relative_to(paths.REPO):
        raise ValueError(
            "checkpoint reports must be outside the checkout and checkpoint storage"
        )
    summary = safe(summary_path(path))
    if path.exists() or summary.exists():
        path = safe(path.with_name(f"{path.stem}-{uuid.uuid4().hex}.json"))
        safe(summary_path(path))
    return path.absolute()


def proposal(data: object) -> draft.Draft:
    if not isinstance(data, dict) or not isinstance(data.get("audits"), list):
        raise ValueError("invalid draft")
    if not all(
        isinstance(data.get(k), str) for k in ("expression", "source_note", "preamble")
    ):
        raise ValueError("invalid draft data")
    audits: list[draft.Audit] = []
    for audit in data["audits"]:
        if (
            not isinstance(audit, dict)
            or type(audit.get("ability")) is not int
            or not isinstance(audit.get("card"), str)
            or not isinstance(audit.get("text"), str)
        ):
            raise ValueError("invalid draft audit")
        audits.append(draft.Audit(audit["ability"], audit["card"], audit["text"]))
    result = draft.Draft(
        data["expression"], (), data["source_note"], data["preamble"], tuple(audits)
    )
    if not result.complete or inputs.digest(asdict(result)) != inputs.digest(data):
        raise ValueError("incomplete draft")
    return result


class Checkpoint:
    def __init__(
        self,
        directory: Path,
        sources: card.Sources,
        report: Report,
        selection: dict[str, object],
    ) -> None:
        self.directory = directory
        self.report = report
        self.files = Files(directory, sources.cards, report.start_commit)
        self.files.recover()
        self.inputs: dict[str, str] = inputs.snapshot(sources, report.phase_release)
        self.previous: str = inputs.digest([selection, report.measure])
        self.reused: dict[str, str] = {}
        self.executed: list[str] = []
        self.decisions: dict[str, object] = {
            "key": selection["key"],
            "reused": self.reused,
            "executed": self.executed,
        }
        report.note("checkpoint", self.decisions)
        self.baseline: Path | None = None
        self.alive: list[Card] = []
        self.texts: dict[str, str] = {}
        self.keep: set[Path] = set()

    def invalidate(self, stage: str, reason: str) -> None:
        self.decisions.setdefault("restart", {"stage": stage, "reason": reason})

    def signature(self, stage: str) -> dict[str, object]:
        return {
            "previous": self.previous,
            "sources": self.inputs.get(stage),
            "external": inputs.external(stage, self.baseline),
        }

    def cached(self, stage: str) -> dict[str, object] | None:
        if "restart" in self.decisions:
            return None
        path = safe(self.directory / f"{stage}.json")
        if not path.exists():
            self.invalidate(stage, "no saved result")
            return None
        try:
            data = read(path)
            if (
                data.get("inputs") != self.signature(stage)
                or data.get("measure") is not self.report.measure
            ):
                self.invalidate(stage, "inputs changed")
                return None
            if (
                data.get("stage") != stage
                or not re.fullmatch(
                    "[a-f0-9]{40}|[a-f0-9]{64}", str(data.get("commit"))
                )
                or not re.fullmatch("[a-f0-9]{32}", str(data.get("attempt")))
            ):
                raise ValueError("invalid stage metadata")
            return data
        except (ValueError, RecursionError):
            self.invalidate(stage, "invalid checkpoint")
            return None

    def accept(self, stage: str, data: dict[str, object]) -> None:
        self.reused[stage] = str(data["commit"])
        self.previous = inputs.digest(data)

    def record(self, stage: str, result: dict[str, object]) -> None:
        # A change made during the run must not be cached under the original commit.
        inputs.clean(self.report.start_commit, set(self.files.entries))
        data = {
            "stage": stage,
            "commit": self.report.start_commit,
            "measure": self.report.measure,
            "inputs": self.signature(stage),
            "attempt": uuid.uuid4().hex,
            **result,
        }
        save(self.directory / f"{stage}.json", data)
        self.executed.append(stage)
        self.previous = inputs.digest(data)

    def drafts(self, names: Sequence[str], sources: card.Sources) -> Selection | None:
        data = self.cached("draft")
        if data is None:
            return None
        try:
            rows = data["cards"]
            if not isinstance(rows, list):
                raise ValueError("invalid drafts")
            proposals = {row["store"]: proposal(row["draft"]) for row in rows}
            selection = selecting.select(
                [], sources, draft.Drafter(sources), manifest=names, cached=proposals
            )
            texts: dict[str, str] = {}
            for row in rows:
                text = row["text"]
                if not isinstance(text, str) or marker.stamp(text) != text:
                    raise ValueError("invalid marker")
                texts[row["name"]] = text
            expected = self.identities(selection, texts)
            if (
                inputs.digest(expected) != inputs.digest(rows)
                or selection.skipped_names != data["skipped"]
            ):
                raise ValueError("selection changed")
        except (KeyError, TypeError, ValueError, RecursionError):
            self.invalidate("draft", "invalid draft checkpoint")
            return None
        self.accept("draft", data)
        self.texts = texts
        return selection

    def identities(
        self, selection: Selection, texts: dict[str, str]
    ) -> list[dict[str, object]]:
        groups = set_groups.SetGroups()
        return [
            {
                "store": record["name"],
                "name": set_groups.file_name(record),
                "record": inputs.digest(record),
                "draft": asdict(found),
                "path": groups.card_path(record, self.files.root)
                .relative_to(self.files.root)
                .as_posix(),
                "text": texts[set_groups.file_name(record)],
            }
            for record, found in selection.chosen
        ]

    def save_drafts(self, selection: Selection) -> None:
        from . import driver

        if "draft" not in self.reused:
            formatted = driver.texts(selection.chosen)
            self.texts = {
                driver.engine_name(record): content
                for (record, _), content in zip(
                    selection.chosen, formatted, strict=True
                )
            }
            self.record(
                "draft",
                {
                    "cards": self.identities(selection, self.texts),
                    "skipped": selection.skipped_names,
                },
            )

    def validate(self) -> None:
        inputs.clean(self.report.start_commit, self.keep)
        if any(not self.files.present(path) for path in self.keep):
            raise ValueError("missing verified draft")

    def prepare(self, selection: Selection, steps: Sequence[str]) -> list[Card]:
        from . import driver

        groups = set_groups.SetGroups()
        cards = [
            driver.Card(
                driver.engine_name(record),
                groups.card_path(record, self.files.root),
                groups.group_of(record),
                found,
                record,
                self.files,
            )
            for record, found in selection.chosen
        ]
        names = [c.name for c in cards]
        if len(set(names)) != len(cards) or len({c.path for c in cards}) != len(cards):
            raise ValueError("duplicate card identity or file path in manifest")
        for name in names:
            self.report.add(name)
        self.alive = cards
        present = names
        for step in steps:
            data = self.cached(step)
            if data is None:
                break
            try:
                candidate = Report(
                    [],
                    measure=self.report.measure,
                    failures=self.report.failures,
                    debts=self.report.debts,
                )
                candidate.restore(data.get("report"), names, step)
                alive, restored = self.membership(cards, candidate)
                if data.get("alive") != alive or data.get("present") != restored:
                    raise ValueError("invalid stage membership")
            except (ValueError, TypeError):
                self.invalidate(step, "invalid saved report or membership")
                break
            self.report.failures = candidate.failures
            self.report.debts = candidate.debts
            self.report.notes.update(candidate.notes)
            self.alive = [c for c in cards if c.name in alive]
            present = restored
            self.accept(step, data)
        self.files.publish(
            {c.path: self.texts[c.name] for c in cards if c.name in present}
        )
        return cards

    def membership(
        self, cards: list[Card], report: Report
    ) -> tuple[list[str], list[str]]:
        """Build errors and generated crashes remove files. Other failures can still be
        compiled into subsequent checks, even when the card is no longer a survivor."""
        present = [
            c.name
            for c in cards
            if not any(
                failure["outcome"] == "build"
                or failure["bucket"] == "generated:crashed"
                for failure in report.failures[c.name]
            )
        ]
        # A render failure leaves its file in the build but stops the card in both modes.
        alive = [
            name
            for name in present
            if not report.failures[name]
            or (
                report.measure
                and all(f["outcome"] != "render" for f in report.failures[name])
            )
        ]
        return alive, present

    def completed(self, step: str, cards: list[Card], alive: list[Card]) -> None:
        if self.report.has_incomplete_checks() or not self.report.completed:
            raise InfrastructureError(
                step, "checkpoint:incomplete", "missing verification verdict"
            )
        survivors = [c.name for c in alive]
        present = [
            c.name
            for c in cards
            if c.path in self.files.entries and self.files.present(c.path)
        ]
        if (survivors, present) != self.membership(cards, self.report):
            raise InfrastructureError(
                step, "checkpoint:membership", "unexpected survivors or files"
            )
        # The first oracle invocation can install the pinned pack and resolve its
        # classpath. Record the dependencies it actually used after that setup.
        self.record(
            step,
            {"alive": survivors, "present": present, "report": self.report.progress()},
        )
