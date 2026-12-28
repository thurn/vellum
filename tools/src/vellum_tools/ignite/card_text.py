"""List and run Ignite's per-card Oracle text checks."""

from __future__ import annotations

import contextlib
import hashlib
import json
import os
import sys
from pathlib import Path
from typing import cast

from .. import card_files, card_store, card_text, paths, render_diff
from . import Listed, Result

ALLOWLIST_CHECK = "card-text:allowlist"


def card_check(path: Path) -> str:
    """A card file's check: `card-text:<crate>/<set>/<card>`, its path under engine/cards."""
    return "card-text:" + path.relative_to(card_files.CARDS).with_suffix("").as_posix()


CARD_TEXT_DIGEST = "card-text-v1"


def card_digest(entry: object) -> str:
    """A card check's digest: it stands for the card's allowlist entry, or its absence, so an
    edit to one entry reruns only that card's check."""
    if entry is None:
        return CARD_TEXT_DIGEST
    payload = json.dumps([CARD_TEXT_DIGEST, entry], sort_keys=True).encode()
    return hashlib.sha256(payload).hexdigest()


def groups() -> dict[str, list[str]]:
    """Crate names are the first component of per-card checks."""
    return {
        "groups": sorted(p.name for p in card_files.CARDS.iterdir() if p.is_dir()),
        "reserved": ["allowlist"],
    }


def list_checks(selected: list[str] | None = None) -> list[Listed]:
    if selected is None:
        files = card_files.files(card_files.CARDS)
    else:
        files = [
            p
            for crate in sorted(set(selected) & set(groups()["groups"]))
            for p in sorted((card_files.CARDS / crate).glob("*/*.rs"))
        ]
    entries = card_text.allowlist_entries(files, paths.REPO)
    checks: list[Listed] = []
    for p in files:
        path = p.relative_to(paths.REPO).as_posix()
        checks.append(
            Listed(card_check(p), [path], digest=card_digest(entries.get(path)))
        )
    if selected is None:
        allow = card_text.allowlist_inputs(entries)
        checks.append(
            Listed(ALLOWLIST_CHECK, allow, digest=card_text.allowlist_digest(allow))
        )
    return checks


# Above this many card comparisons, one full render is cheaper than selecting individual cards.
RENDER_ALL_LIMIT = 100

# The last render of every card, which later commands on the same renderer reuse.
RENDER_CACHE: Path = paths.REPO / "engine/target/card-text-renders.json"


def _rendered_all(binary: Path) -> render_diff.Rendered | str:
    """Every card's rendered faces. Ignite splits a large selection into several commands, and
    each would render the whole pool again, so the render is saved under a digest of `binary`,
    which holds every card definition and the renderer."""
    try:
        with binary.open("rb") as program:
            key = hashlib.file_digest(program, "sha256").hexdigest()
    except OSError:
        return render_diff.rendered([], binary)
    # A missing or unreadable saved render only costs another render.
    with contextlib.suppress(OSError, ValueError):
        saved = json.loads(RENDER_CACHE.read_text(encoding="utf-8"))
        if saved["binary"] == key:
            return [
                (name, [render_diff.Face(*face) for face in faces])
                for name, faces in saved["cards"]
            ]
    texts = render_diff.rendered([], binary)
    if not isinstance(texts, str):
        cards = [(name, [(f.name, f.text) for f in faces]) for name, faces in texts]
        # Commands may run at once: each writes its own file and renames it into place.
        partial = RENDER_CACHE.with_name(f"{RENDER_CACHE.name}.{os.getpid()}")
        try:
            partial.parent.mkdir(parents=True, exist_ok=True)
            partial.write_text(
                json.dumps({"binary": key, "cards": cards}), encoding="utf-8"
            )
            partial.replace(RENDER_CACHE)
        except OSError as error:
            partial.unlink(missing_ok=True)
            print(f"card-text: the render was not saved: {error}", file=sys.stderr)
    return texts


def card_path(check: str) -> Path:
    """The card file for a `card-text:<crate>/<set>/<card>` check."""
    return card_files.CARDS / f"{check.removeprefix('card-text:')}.rs"


def _rendered_faces(
    canonical: str,
    record: card_store.Json,
    rendered_by_name: dict[str, list[render_diff.Face]],
    store: card_store.Store,
) -> list[render_diff.Face] | None:
    """The rendered faces for `canonical` in `rendered_by_name`, resolving front-face names for
    split and double-faced cards through `store`."""
    if canonical in rendered_by_name:
        return rendered_by_name[canonical]
    faces = cast("list[card_store.Json]", record.get("faces", []))
    if faces:
        front = str(faces[0]["name"])
        if front in rendered_by_name:
            found = store.card(front)
            if found and str(found["name"]) == canonical:
                return rendered_by_name[front]
    return None


def results_for(
    named: dict[str, str],
    diffs: dict[str, render_diff.Diff],
    allowlist: card_store.Json,
    exact: set[str],
    wanted: list[str],
    present: set[str] | None = None,
) -> list[Result]:
    """Each wanted check's result, where `named` maps each card file's check to its card's name,
    `diffs` holds each rendered card's comparison with its Oracle text, `present` holds every
    rendered card's canonical name when `ALLOWLIST_CHECK` is checked without comparing every card
    (defaulting to `diffs`), and the allowlist is `card_text`'s, as are the
    names in `exact`. A file whose card the store lacks or that did not render fails;
    `ALLOWLIST_CHECK` fails on entries naming no card file. A check whose card no longer needs
    its entry says so, whether it passes or fails."""
    known = diffs if present is None else present
    results: list[Result] = []
    for check in wanted:
        notes: list[str] = []
        if check == ALLOWLIST_CHECK:
            stale = {n: e for n, e in allowlist.items() if n not in known}
            found = card_text.problems({}, stale, exact)
        elif check not in named:
            found = [f"{check}: the card store has no card for this file"]
        elif named[check] not in diffs:
            found = [f"{named[check]} did not render"]
        else:
            name = named[check]
            entry = {name: allowlist[name]} if name in allowlist else {}
            found = card_text.problems({name: diffs[name]}, entry, exact)
            notes = list(card_text.unneeded({name: diffs[name]}, entry, exact).values())
        outcome = "fail" if found else "pass"
        results.append(Result(check, outcome, "\n".join(found + notes)))
    return results


def run(checks: list[str]) -> list[Result]:
    wanted = [c for c in checks if c.startswith("card-text:")]
    if not wanted:
        return []
    check_allowlist = ALLOWLIST_CHECK in wanted
    wanted_cards = list(dict.fromkeys(c for c in wanted if c != ALLOWLIST_CHECK))
    allowlist = card_text.load(card_text.ALLOWLIST)
    named: dict[str, str] = {}
    records: dict[str, card_store.Json] = {}
    exact: set[str] = set()
    with card_store.Store(card_store.STORE) as store:
        for check in wanted_cards:
            path = card_path(check)
            if not path.is_file():
                continue
            source = path.read_text(encoding="utf-8")
            record = card_text.card_record(path, source, store)
            if record is not None:
                canonical = str(record["name"])
                named[check] = canonical
                records[canonical] = record
                if card_text.exact_text(source):
                    exact.add(canonical)
        binary = paths.built_program(paths.REPO, "engine/target/debug/vellum_scenario")
        requested = list(records)
        if check_allowlist:
            requested.extend(name for name in allowlist if name not in records)
        if len(records) > RENDER_ALL_LIMIT:
            texts = _rendered_all(binary)
        elif requested:
            texts = render_diff.rendered_written(requested, binary)
        else:
            texts = []
        if isinstance(texts, str):
            print(f"card-text: {texts}", file=sys.stderr)
            return []
        rendered_by_name = dict(texts)
        diffs: dict[str, render_diff.Diff] = {}
        for canonical, record in records.items():
            faces = _rendered_faces(canonical, record, rendered_by_name, store)
            if faces is not None:
                diffs[canonical] = render_diff.compare(
                    canonical, render_diff.oracle_faces(record), faces
                )
        present: set[str] | None = None
        if check_allowlist:
            present = set()
            for name in allowlist:
                if name in rendered_by_name:
                    present.add(name)
                elif " // " in name:
                    front = name.split(" // ", 1)[0]
                    if front in rendered_by_name:
                        found = store.card(front)
                        if found and str(found["name"]) == name:
                            present.add(name)
    return results_for(named, diffs, allowlist, exact, wanted, present)
