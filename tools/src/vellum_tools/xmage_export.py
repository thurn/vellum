"""Exports scenarios as XMage tests: one test method per scenario, each written by an
`xmage.Exporter`, or marked unsupported with the reason."""

from __future__ import annotations

from collections.abc import Sequence
from typing import cast

from . import oracle_names
from .card_facts import DERIVED_PREFIX, Json, Unsupported
from .oracle_tokens import xmage_token
from .outlets import refuse_outlet_payments
from .random_choices import (
    refuse_battlefield_throw,
    refuse_random_choices,
    refuse_random_discard_plays,
    refuse_random_keywords,
    refuse_random_piles,
)
from .xmage import Exporter
from .xmage_card_bugs import refuse_card_bugs, refuse_phasing
from .xmage_optional import leave_out_exile_offers
from .xmage_java import (
    Export,
    Faces,
    method_name,
    refuse_teams,
    setup_cards,
    xmage_spelling,
)


def export_one(entry: Json, index: int, faces: Faces, cards: set[str]) -> Export:
    return _export_one(entry, index, faces, {xmage_spelling(c) for c in cards})


def _export_one(
    entry: Json,
    index: int,
    faces: Faces,
    known: set[str],
    classify_failures: bool = False,
) -> Export:
    """Translate with the oracle's normalized card names shared across the dump."""
    export = Export(
        card=cast(str, entry["card"]),
        scenario=cast(str, entry["name"]),
        method=method_name(index, cast(str, entry["name"])),
        classify_failures=classify_failures,
    )
    if "failure" in entry:
        export.unsupported = f"Vellum fails it: {entry['failure']}"
        return export
    if cast(Json, entry["setup"]).get("shared") is not None:
        export.unsupported = "no oracle plays a shared library"
        return export
    try:
        refuse_teams(cast(Json, entry["setup"]))
        writer = Exporter(entry, faces, export)
        named = writer.cards.faces
        missing = sorted(
            c
            for c in {writer.cards.printed_name(n) for n in setup_cards(entry)}
            if xmage_spelling(oracle_names.renamed("xmage").get(c, c)) not in known
            and xmage_token(c, named) is None
        )
        if missing:
            raise Unsupported(f"XMage lacks {', '.join(missing)}")
        trace = cast(list[Json], entry.get("trace", []))
        refuse_battlefield_throw(writer.cards, trace)
        if any(position.get("subgame_depth") for position in trace):
            raise Unsupported("the exporter cannot script turns in a subgame")
        writer.cards.refuse_unplaceable_setup(writer.setup)
        refuse_outlet_payments(
            writer.cards, writer.setup, cast(list[Json], entry["actions"])
        )
        refuse_random_choices(writer.cards, writer.setup)
        refuse_random_piles(writer.cards, entry)
        refuse_random_keywords(writer.cards, entry)
        refuse_random_discard_plays(cast(list[Json], entry["actions"]), trace)
        random_trace = trace if export.card == "Generated" else []
        refuse_card_bugs(writer.setup, cast(list[Json], entry["actions"]), random_trace)
        if export.scenario.startswith(DERIVED_PREFIX):
            active = cast(list[Json], writer.setup["players"])[writer.active]
            refuse_phasing(cast(list[object], active.get("battlefield", [])))
        leave_out_exile_offers(writer)
        writer.run()
    except Unsupported as e:
        export.unsupported = str(e)
        export.body.clear()
    return export


def export_all(
    dump: Sequence[Json],
    faces: Faces,
    cards: set[str],
    indices: Sequence[int] | None = None,
    *,
    classify_failures: bool = False,
) -> list[Export]:
    """Each scenario of `dump` as a test method. A method's name starts with the scenario's
    place among its card's, counted from 1: from `indices` when given (where it stood in the
    whole dump, for exports of a part of it), else from its place in `dump`."""
    known = {xmage_spelling(c) for c in cards}
    counters: dict[str, int] = {}
    exports = []
    for i, entry in enumerate(dump):
        card = cast(str, entry["card"])
        counters[card] = counters.get(card, 0) + 1
        index = counters[card] if indices is None else indices[i]
        exports.append(_export_one(entry, index, faces, known, classify_failures))
    return exports
