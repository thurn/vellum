"""The git merge driver for JSON data files that concurrent changes add entries to.

`data/efficiency-changes.json` and the three oracle lists (`data/oracle-exporter-gaps.json`,
`data/oracle-divergences.json`, `data/oracle-unconfirmed.json`) are arrays, and `data/card-text-allowlist.json` and
`data/rulings-ledger.json` are objects keyed by card name. Two changes in flight that each add an entry at the end conflict in git's
text merge even though the additions are independent, and a landing that conflicts has to be
rebased by hand and run its whole gate again. On 2026-11-19 three of about twenty Ignite
rebases stopped on the first file. On 2026-12-22 three of the first five card batches of
one set stopped on the allowlist, and one of them ran its landing's checks three times.

The driver merges the three versions as JSON. For an array, added entries stay at their
position among the base entries. When both sides insert at the same position, ours go first.
An entry added on both sides is kept once. Each base entry is merged by itself: a side's edit
or removal is kept when the other side left that entry alone or did the same. For an object,
each key is merged by itself: a side's addition, edit or removal is kept when the other side
left that key alone or did the same, and keys that all three versions hold in sorted order
stay sorted. Two different edits are a conflict, which falls back to
git's text merge with conflict markers, except where the two values can be merged themselves.
Objects are merged key by key, as `data/pytest-reads.json` holds its entries under one key, and
sorted lists of strings are merged as sets: what either side added is in, and what either side
removed is out. Lists of objects, as `data/unprinted-tokens.json` holds under one key, are
merged entry by entry, as a file that is one array is. The entries of the two lists that `oracle_lists` wraps at 80 columns are compared
by what they say, so a side that only wrapped them differently has not edited them.

Git runs it from the worktree's top folder as `python3 <this file> %O %A %B %P`
(`vellum_tools.merge_drivers.install`, which `vl` runs before every command, sets that up
in the repository's config, and .gitattributes names the driver). It writes the result
into the `%A` file and exits 0, or 1 on a conflict. Standard library only: git runs this
file alone, not through `vl`'s environment.
"""

from __future__ import annotations

import json
import subprocess
import sys
from difflib import SequenceMatcher
from pathlib import Path

if __package__:
    from . import oracle_lists
else:
    # Git runs this file alone, with its folder as the first place imports are looked for.
    import oracle_lists  # type: ignore[import-not-found, no-redef]

# The driver's name in .gitattributes and the repository's config.
NAME = "efficiency-changes"
# This file, from the worktree's top folder, where git runs merge drivers.
SCRIPT = "tools/src/vellum_tools/efficiency_merge.py"


class Conflict(Exception):
    """Both sides changed the entries that were already in the file, in different ways."""


def entry_key(entry: object) -> str:
    return json.dumps(entry, sort_keys=True)


def array_changes(
    base: list[str], side: list[object]
) -> tuple[dict[int, list[object]], dict[int, list[object]]]:
    """Base entries replaced or removed, and additions before each base position."""
    edits: dict[int, list[object]] = {}
    additions: dict[int, list[object]] = {}
    matcher = SequenceMatcher(
        None, base, [entry_key(entry) for entry in side], autojunk=False
    )
    for tag, start, stop, first, last in matcher.get_opcodes():
        if tag == "equal":
            continue
        # Pair entries in a changed run. Any excess entries are additions after that run.
        replacement = side[first:last]
        for index in range(start, stop):
            offset = index - start
            edits[index] = replacement[offset : offset + 1]
        if stop - start < len(replacement):
            additions[stop] = replacement[stop - start :]
    return edits, additions


def merge_arrays(
    old: list[object], mine: list[object], other: list[object]
) -> list[object]:
    """Apply compatible edits and keep the additions in base order."""
    base = [entry_key(entry) for entry in old]
    my_edits, my_additions = array_changes(base, mine)
    their_edits, their_additions = array_changes(base, other)
    if any(my_edits[i] != their_edits[i] for i in my_edits.keys() & their_edits.keys()):
        raise Conflict("an entry that was already in the file")
    edits = {**my_edits, **their_edits}
    merged: list[object] = []
    added: set[str] = set()
    for index in range(len(old) + 1):
        for entry in [*my_additions.get(index, []), *their_additions.get(index, [])]:
            key = entry_key(entry)
            if key not in added:
                merged.append(entry)
                added.add(key)
        if index < len(old):
            merged.extend(edits.get(index, [old[index]]))
    return merged


def merge_objects(
    old: dict[str, object], mine: dict[str, object], other: dict[str, object]
) -> dict[str, object]:
    """Each key's value from the side that changed it, in ours' order and then theirs',
    or sorted when each version's keys are."""
    absent = object()
    merged: dict[str, object] = {}
    for key in [*mine, *(k for k in other if k not in mine)]:
        was, a, b = (side.get(key, absent) for side in (old, mine, other))
        if a != was and b != was and a != b:
            value = merge_values(key, None if was is absent else was, a, b)
        else:
            value = a if a != was else b
        if value is not absent:
            merged[key] = value
    if all(list(side) == sorted(side) for side in (old, mine, other)):
        return dict(sorted(merged.items()))
    return merged


def string_set(value: object) -> set[str] | None:
    """The strings of a list that holds each once in sorted order, or None for anything else."""
    if not isinstance(value, list):
        return None
    strings = {entry for entry in value if isinstance(entry, str)}
    return strings if value == sorted(strings) else None


def object_list(value: object) -> list[object] | None:
    """A list that holds only objects, or None for anything else."""
    if isinstance(value, list) and all(isinstance(entry, dict) for entry in value):
        return value
    return None


def merge_values(key: str, was: object, a: object, b: object) -> object:
    """The merge of two different edits of one key's value, which was None if the key is new."""
    if isinstance(a, dict) and isinstance(b, dict):
        if was is None:
            return merge_objects({}, a, b)
        if isinstance(was, dict):
            return merge_objects(was, a, b)
    entries = [object_list(side) for side in ([] if was is None else was, a, b)]
    if entries[0] is not None and entries[1] is not None and entries[2] is not None:
        return merge_arrays(entries[0], entries[1], entries[2])
    old = string_set([] if was is None else was)
    mine, other = string_set(a), string_set(b)
    if old is None or mine is None or other is None:
        raise Conflict(f"the entry of {key!r}")
    return sorted((mine | other) - (old - mine) - (old - other))


def merge(base: str, ours: str, theirs: str) -> str:
    """The merged text of the file from its three versions' texts, with non-ASCII characters
    escaped if ours escapes them. Raises `Conflict` when both sides changed an entry
    differently, and `ValueError` when the versions are not all JSON arrays or all objects.
    """
    old, mine, other = (json.loads(text) for text in (base, ours, theirs))
    merged: object
    if all(isinstance(side, list) for side in (old, mine, other)):
        merged = merge_arrays(old, mine, other)
    elif all(isinstance(side, dict) for side in (old, mine, other)):
        merged = merge_objects(old, mine, other)
    else:
        raise ValueError("not a JSON array or object like the other versions")
    return json.dumps(merged, indent=2, ensure_ascii=ours.isascii()) + "\n"


def main(argv: list[str]) -> int:
    """Git's call: `%O %A %B [%P]`. Writes the merge into the `%A` file and returns 0, or on a
    conflict leaves git's text merge with conflict markers there and returns 1."""
    base, ours, theirs = (Path(a) for a in argv[:3])
    shown = argv[3] if len(argv) > 3 else "efficiency-changes.json"
    wrapped = Path(shown).name in oracle_lists.NAMES
    try:
        if wrapped:
            versions = [
                json.dumps(oracle_lists.entries(p)) for p in (base, ours, theirs)
            ]
            merged = oracle_lists.text(json.loads(merge(*versions)))
        else:
            versions = [p.read_text(encoding="utf-8") for p in (base, ours, theirs)]
            merged = merge(*versions)
    except Conflict as conflict:
        print(f"{NAME}: both sides changed {conflict} in {shown}", file=sys.stderr)
    except ValueError as error:
        print(f"{NAME}: {shown} cannot be merged as JSON: {error}", file=sys.stderr)
    else:
        ours.write_text(merged, encoding="utf-8", newline="\n")
        return 0
    labels = [
        "-L",
        f"{shown} (ours)",
        "-L",
        f"{shown} (base)",
        "-L",
        f"{shown} (theirs)",
    ]
    subprocess.run(
        ["git", "merge-file", *labels, str(ours), str(base), str(theirs)], check=False
    )
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
