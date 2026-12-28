"""`card new <name>...`: starts cards' files.

For each card it writes the generated header and whatever the drafter can translate, or the
smallest definition when no clause has a draft. When it writes a draft it also
renders the file and reports differences from Oracle text. One build renders every card named.

It refuses a card that already has a file, a card complete from the store, whose set crate's
build writes its definition, and a name the store lacks, with `card brief`'s message. An
unimplemented card is a record in the store, so this is only for starting work on a
card someone is about to write.
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path
from typing import cast

from . import (
    card,
    card_files,
    card_header,
    card_store,
    draft,
    nearest,
    render_diff,
    set_groups,
    store_cards,
)

Json = card_store.Json


def definition(
    record: Json, expression: str = "", preamble: str = "", scenarios: bool = True
) -> str:
    """The draft or the card's smallest definition, after its header, with an empty
    `scenarios` module unless `scenarios` is false."""
    faces = cast(list[Json], record["faces"])
    if expression:
        card = expression
    elif len(faces) == 1:
        card = f"Printed::{set_groups.camel(str(faces[0]['name']))}.card()"
    else:
        printed = ", ".join(
            f"Printed::{set_groups.camel(str(f['name']))}" for f in faces
        )
        name = set_groups.camel(set_groups.file_name(record))
        shape = set_groups.camel(str(faces[0]["name"]))
        card = (
            f"card_with_shape(\n    Card::{name},\n"
            f"    PrintedShape::{shape},\n    &[{printed}],\n)"
        )
    text = (
        "\n"
        "use crate::prelude::*;\n"
        f"{preamble}"
        "\n"
        f"pub static CARD: CardDef = {card};\n"
    )
    if not scenarios:
        return text
    return (
        f"{text}"
        "\n"
        '#[cfg(feature = "scenarios")]\n'
        "pub mod scenarios {\n"
        "    use crate::prelude::*;\n"
        "\n"
        "    pub const SCENARIOS: &[Scenario] = &[];\n"
        "}\n"
    )


def card_types(record: Json) -> str:
    """The card types of the card's first face: "Legendary Planeswalker" of "Legendary
    Planeswalker — Jace"."""
    face = cast(list[Json], record["faces"])[0]
    return str(face.get("type_line", "")).split(" — ")[0]


def model(record: Json, sources: card.Sources) -> tuple[str, Path] | None:
    """The implemented card of the same card types whose rules text is nearest the card's,
    with its file; None when no such card shares a word with it."""
    files = card_files.implemented(sources.cards, sources.store)
    wanted = card_types(record)
    with card_store.Store(sources.store) as store:
        alike = [n for n in files if (r := store.card(n)) and card_types(r) == wanted]
        near = nearest.nearest(
            nearest.rules_text(record), str(record["name"]), store, alike, most=1
        )
    return (near[0], files[near[0]]) if near else None


def start(
    name: str, sources: card.Sources, drafter: draft.Drafter
) -> tuple[Json, draft.Draft, Path] | None:
    """Writes the file of the card `name` and returns its record, draft and path; None, with
    the reason printed, when the card gets no file."""
    with card_store.Store(sources.store) as store:
        found = card.find(name, store)
    if isinstance(found, str):
        print(f"card: {found}", file=sys.stderr)
        return None
    name = str(found["name"])
    path = set_groups.SetGroups().card_path(found, sources.cards)
    if path.is_file():
        print(
            f"card new: {name} already has a file, {card.where(path)}", file=sys.stderr
        )
        return None
    if store_cards.complete(found) is not None:
        print(
            f"card new: {name} is complete from the store: the build of "
            f"{set_groups.SetGroups().group_of(found)} writes its definition, so it needs "
            "no file",
            file=sys.stderr,
        )
        return None
    crate = path.parent.parent
    if not (crate / "Cargo.toml").is_file():
        print(
            f"card new: there is no set crate {card.where(crate)}; `just card crates` "
            "writes it",
            file=sys.stderr,
        )
        return None
    proposal = drafter.draft(found)
    path.parent.mkdir(exist_ok=True)
    source = card_header.header(found) + definition(
        found, proposal.expression, proposal.preamble
    )
    try:
        with path.open("x", encoding="utf-8") as file:
            file.write(source)
    except FileExistsError:
        print(
            f"card new: {name} already has a file, {card.where(path)}", file=sys.stderr
        )
        return None
    # A long name can take a line past rustfmt's width; formatting is best effort.
    subprocess.run(
        ["rustfmt", "--edition", "2024", str(path)], check=False, capture_output=True
    )
    return found, proposal, path


def run(args: argparse.Namespace, sources: card.Sources = card.Sources()) -> int:
    render_error: str | None = None

    def render(names: list[str]) -> render_diff.Rendered | str:
        nonlocal render_error
        if render_error is not None:
            return render_error
        result = render_diff.rendered(names)
        if isinstance(result, str):
            render_error = result
        return result

    drafter = draft.Drafter(sources, renderer=render)
    written: list[tuple[Json, draft.Draft, Path]] = []
    for name in args.names:
        started = start(name, sources, drafter)
        if started is not None:
            written.append(started)
        if render_error is not None:
            break
    drafted = [
        str(found["name"]) for found, proposal, _ in written if proposal.expression
    ]
    # Rendering compiles the new files, so one build serves every card.
    rendered: render_diff.Rendered | str | None = render_error
    if rendered is None:
        rendered = render_diff.rendered(drafted) if drafted else []
    if isinstance(rendered, str):
        print("card new: could not render card files.", file=sys.stderr)
        print(rendered, file=sys.stderr)
        return 1
    for found, proposal, path in written:
        name = str(found["name"])
        print(f"card new: wrote {card.where(path)}")
        if proposal.expression:
            mine = [one for one in rendered if one[0] == name]
            print(draft.render_status(found, mine))
        if proposal.source_note:
            print(proposal.source_note)
        near = model(found, sources) if not proposal.complete else None
        if near is not None:
            print(
                f"  The nearest {card_types(found)} implemented: {near[0]}, "
                f"{card.where(near[1])}"
            )
        print(f'  Next: `just card brief "{name}"`, then `just card check "{name}"`.')
    return 0 if len(written) == len(args.names) else 1


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser(
        "new", help="start cards' files with their headers and drafts"
    )
    p.add_argument(
        "names", nargs="+", help="the cards' names or slugs, e.g. 'Lightning Bolt'"
    )
    p.set_defaults(func=run)
