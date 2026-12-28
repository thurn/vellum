"""Which cards `just card ingest` drafts, from the crates or the manifest it is given, and the
manifests that `just card ingest-manifest` writes for it."""

from __future__ import annotations

import argparse
import hashlib
import json
from collections import Counter
from collections.abc import Sequence
from dataclasses import dataclass, field
from pathlib import Path
from typing import cast

from .. import (
    card,
    card_store,
    draft,
    phase_coverage,
    set_groups,
    set_plan,
    store_cards,
)
from .report import Report, load

Json = card_store.Json


@dataclass
class Selection:
    # The selected cards' records and complete drafts, by name order.
    chosen: list[tuple[Json, draft.Draft]]
    # Why each other card of the crates was left out, with how many.
    skipped: Counter[str]
    # The reason for each skipped store name in an explicit manifest.
    skipped_names: dict[str, str] = field(default_factory=dict)


def _validate_manifest_names(raw: object) -> list[str]:
    """Validates that `raw` is a non-empty, sorted, unique list of non-empty card names."""
    if not isinstance(raw, list) or not raw:
        raise ValueError("manifest must be a non-empty JSON array of card names")
    names: list[str] = []
    for item in raw:
        if not isinstance(item, str) or not item.strip():
            raise ValueError("manifest entries must be non-empty strings")
        names.append(item)
    if len(set(names)) != len(names):
        raise ValueError("manifest contains duplicate card names")
    if names != sorted(names):
        raise ValueError("manifest card names must be sorted")
    return names


def load_manifest(path: Path) -> list[str]:
    """Reads and validates an explicit card manifest JSON file."""
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as error:
        raise ValueError(f"cannot read manifest {path}: {error}") from error
    return _validate_manifest_names(raw)


def manifest_sha256(path: Path) -> str:
    """Returns the SHA-256 hex digest of `path`'s raw bytes."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def _skip_reason(
    record: Json,
    groups: set_groups.SetGroups,
    sources: card.Sources,
    escalations: dict[str, Json],
) -> str | None:
    """Returns why `record` is skipped before drafting, or None if it should be drafted."""
    name = str(record["name"])
    if groups.card_path(record, sources.cards).is_file():
        return "has a file"
    if store_cards.complete(record) is not None:
        return "complete from the store"
    if name in escalations:
        return "escalated"
    if record.get("layout") not in draft.DRAFTED_LAYOUTS:
        return f"layout {record.get('layout')}"
    return None


@dataclass
class Manifest:
    """The eligible records, skips and crate scope resolved before drafting a manifest."""

    records: list[Json]
    skipped: dict[str, str]
    crates: list[str]

    def select(
        self, drafter: draft.Drafter, cached: dict[str, draft.Draft] | None = None
    ) -> Selection:
        chosen: list[tuple[Json, draft.Draft]] = []
        skipped = dict(self.skipped)
        for record in self.records:
            name = str(record["name"])
            proposal = drafter.draft(record) if cached is None else cached.get(name)
            if proposal is not None and proposal.complete:
                chosen.append((record, proposal))
            else:
                skipped[name] = "incomplete draft"
        return Selection(
            chosen, Counter(skipped.values()), dict(sorted(skipped.items()))
        )


def prepare_manifest(names: Sequence[str], sources: card.Sources) -> Manifest:
    """Look up only the manifest's exact store names, then check which cards can be drafted."""
    names = _validate_manifest_names(list(names))
    by_name: dict[str, Json] = {}
    with card_store.Store(sources.store) as store:
        for name in names:
            for record in store.entries(card_store.key("card", name)):
                if record.get("name") == name and "first_set" in record:
                    by_name[name] = record
    unknown = [name for name in names if name not in by_name]
    if unknown:
        sample = ", ".join(unknown[:5])
        raise ValueError(f"unknown card(s) in manifest: {sample}")
    groups = set_groups.SetGroups()
    escalations = cast(dict[str, Json], set_plan.read_object(sources.escalations))
    crates: set[str] = set()
    eligible: list[Json] = []
    skipped: dict[str, str] = {}
    for name in names:
        record = by_name[name]
        try:
            crates.add(groups.group_of(record))
        except LookupError as error:
            raise ValueError(f"card {name!r} has no crate") from error
        reason = _skip_reason(record, groups, sources, escalations)
        if reason is None:
            eligible.append(record)
        else:
            skipped[name] = reason
    return Manifest(eligible, skipped, sorted(crates))


def select(
    crates: Sequence[str],
    sources: card.Sources,
    drafter: draft.Drafter,
    limit: int | None = None,
) -> Selection:
    groups = set_groups.SetGroups()
    escalations = cast(dict[str, Json], set_plan.read_object(sources.escalations))
    skipped: Counter[str] = Counter()
    chosen: list[tuple[Json, draft.Draft]] = []
    records = sorted(
        phase_coverage.all_records(sources.store), key=lambda r: str(r["name"])
    )
    for record in records:
        try:
            crate = groups.group_of(record)
        except LookupError:
            continue
        if crate not in crates:
            continue
        reason = _skip_reason(record, groups, sources, escalations)
        if reason is not None:
            skipped[reason] += 1
        elif limit is not None and len(chosen) >= limit:
            skipped["past --limit"] += 1
        elif not (proposal := drafter.draft(record)).complete:
            skipped["incomplete draft"] += 1
        else:
            chosen.append((record, proposal))
    return Selection(chosen, skipped)


def generate_manifests(
    sources: card.Sources,
    drafter: draft.Drafter | None = None,
    *,
    reports: Sequence[Report] = (),
    outcomes: Sequence[str] = (),
    crates: Sequence[str] = (),
    batch_size: int | None = None,
    limit: int | None = None,
) -> list[list[str]]:
    """Partitions currently eligible complete drafts (optionally filtered by report outcomes
    and crates) into deterministic sorted unique card-name manifests without verification.
    """
    if batch_size is not None and batch_size < 1:
        raise ValueError("--batch-size must be at least 1")
    if limit is not None and limit < 1:
        raise ValueError("--limit must be at least 1")
    if outcomes and not reports:
        raise ValueError("--outcome requires --report")
    allowed_names: set[str] | None = None
    if reports:
        outcome_set = set(outcomes)
        allowed_names = {
            name
            for report in reports
            for name in report.failures
            if not outcome_set or report.outcome(name) in outcome_set
        }
    groups = set_groups.SetGroups()
    escalations = cast(dict[str, Json], set_plan.read_object(sources.escalations))
    crate_set = set(crates)
    active_drafter = drafter or draft.Drafter(sources)
    eligible: list[str] = []
    for record in sorted(
        phase_coverage.all_records(sources.store), key=lambda r: str(r["name"])
    ):
        name = str(record["name"])
        if allowed_names is not None and name not in allowed_names:
            continue
        try:
            crate = groups.group_of(record)
        except LookupError:
            continue
        if crate_set and crate not in crate_set:
            continue
        if _skip_reason(record, groups, sources, escalations) is not None:
            continue
        if not active_drafter.draft(record).complete:
            continue
        eligible.append(name)
    if limit is not None:
        eligible = eligible[:limit]
    if not eligible:
        return []
    if batch_size is None:
        return [eligible]
    return [eligible[i : i + batch_size] for i in range(0, len(eligible), batch_size)]


def write_manifests(batches: Sequence[Sequence[str]], out: Path) -> list[Path]:
    """Writes manifest batches to a single JSON file or a directory of `manifest-NNN.json`."""
    if not batches:
        raise ValueError("no eligible cards matched for manifest generation")
    if len(batches) == 1 and out.suffix == ".json":
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps(list(batches[0]), indent=1) + "\n", encoding="utf-8")
        return [out]
    out.mkdir(parents=True, exist_ok=True)
    width = max(3, len(str(len(batches))))
    written: list[Path] = []
    for index, batch in enumerate(batches, 1):
        path = out / f"manifest-{index:0{width}d}.json"
        path.write_text(json.dumps(list(batch), indent=1) + "\n", encoding="utf-8")
        written.append(path)
    return written


def manifest(args: argparse.Namespace, sources: card.Sources = card.Sources()) -> int:
    """`card ingest-manifest`: writes partitioned manifests without verification."""
    try:
        loaded_reports = [load(Path(p)) for p in args.report]
        batches = generate_manifests(
            sources,
            reports=loaded_reports,
            outcomes=args.outcome,
            crates=args.crate,
            batch_size=args.batch_size,
            limit=args.limit,
        )
        written = write_manifests(batches, Path(args.out))
    except (ValueError, OSError, json.JSONDecodeError) as error:
        print(f"card ingest-manifest: {error}")
        return 1
    total = sum(len(batch) for batch in batches)
    print(
        f"card ingest-manifest: wrote {len(written)} manifest(s) covering {total} card(s)"
    )
    return 0
