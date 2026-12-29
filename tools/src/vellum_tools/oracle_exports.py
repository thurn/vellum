"""Prepare each scenario once, before selection, and identify the inputs the oracles run."""

from __future__ import annotations

import hashlib
import json
from collections.abc import Iterable, Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path

from . import card_facts, card_store, forge, xmage_export, xmage_java


def label(entry: Mapping[str, object]) -> str:
    """The scenario name shared by the dump and both oracle reports."""
    return f"{entry['card']} / {entry['name']}"


@dataclass
class Exports:
    """The prepared inputs, including exporter refusals, shared by selection and execution."""

    xmage: list[xmage_java.Export]
    forge: list[dict[str, object]]
    skipped: list[dict[str, object]]
    separate_classes: bool = False

    @staticmethod
    def prepare(
        entries: list[dict[str, object]],
        checkout: Path,
        indices: Sequence[int] | None = None,
        cards: set[str] | None = None,
        *,
        forge_entries: list[dict[str, object]] | None = None,
        xmage_names: Sequence[str] | None = None,
        forge_names: Sequence[str] | None = None,
        classify_failures: bool = False,
    ) -> Exports:
        """Exports `entries`. `indices` gives each one's place among its card's scenarios in
        the whole dump when `entries` is a part of it (`xmage_export.export_all`), and `cards`
        the names XMage implements, when already read from `checkout`. Listings need both
        exports for every entry. A run can request different scenarios from Forge. When
        exporting only cache misses, the names keep the card facts of the original batch.
        """
        java: list[xmage_java.Export] = []
        if entries:
            faces = xmage_java.Faces.load(
                card_store.STORE,
                card_facts.named_cards(entries) if xmage_names is None else xmage_names,
            )
            if cards is None:
                cards = xmage_java.xmage_cards(checkout)
            java = xmage_export.export_all(
                entries, faces, cards, indices, classify_failures=classify_failures
            )
        if forge_entries is None:
            forge_entries = entries
        if not forge_entries:
            return Exports(java, [], [])
        exported, skipped = (
            forge.export(forge_entries, card_store.STORE)
            if forge_names is None
            else forge.export(forge_entries, card_store.STORE, names=forge_names)
        )
        if classify_failures:
            exported = [dict(scenario, classify_failures=True) for scenario in exported]
        return Exports(java, exported, skipped)

    def only(self, entries: Iterable[dict[str, object]]) -> Exports:
        """The exports of `entries`, which are some of those this was prepared from."""
        labels = {label(e) for e in entries}
        return Exports(
            [e for e in self.xmage if f"{e.card} / {e.scenario}" in labels],
            [e for e in self.forge if label(e) in labels],
            [e for e in self.skipped if label(e) in labels],
            self.separate_classes,
        )

    def keys(self) -> dict[str, str]:
        """Hash each method's Java class context and Forge input, or its refusal reason.

        Rendering one method at a time includes imports and the superclass without making
        another scenario in the same card invalidate this one. Method names are retained
        when execution narrows the exports, so the remembered input is what actually runs.
        """
        forge_inputs = {label(e): {"input": e} for e in self.forge}
        forge_inputs.update({label(e): {"unsupported": e} for e in self.skipped})
        keys = {}
        for export in self.xmage:
            name = f"{export.card} / {export.scenario}"
            payload = {
                "xmage": {
                    "java": xmage_java.render_class(export.card, [export]),
                    "unsupported": export.unsupported,
                    "skipped": export.skipped,
                },
                "forge": forge_inputs[name],
            }
            keys[name] = hashlib.sha256(
                json.dumps(payload, sort_keys=True).encode()
            ).hexdigest()
        return keys

    def select(self, entries: Sequence[Mapping[str, object]]) -> Exports:
        """Keep the chosen scenarios without exporting them again."""
        names = {label(e) for e in entries}
        return Exports(
            [e for e in self.xmage if f"{e.card} / {e.scenario}" in names],
            [e for e in self.forge if label(e) in names],
            [e for e in self.skipped if label(e) in names],
            self.separate_classes,
        )
