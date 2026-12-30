"""The git merge driver for `engine/crates/vellum_kernel/src/table/capability.rs`.

`Capability` is an enum in which each variant states its number and a new one takes the number
after the highest. The file holds the end of the enum's list, as the body of the macro call that
`capability/more_kinds.rs` and `capability/kinds.rs` start it with, and new variants go there. Two changes in flight that each add a capability therefore add different
lines at the same place, with the same number, and git's text merge conflicts although the two
have nothing to do with each other. On 2026-12-23 (UTC) 28 of the 86 landings that ended in a
rebase conflict on three machines had this file among the conflicting ones, more than any other.

The driver starts from git's text merge and changes only two things:

- When the text merge conflicts, the enum holds ours' variants and then the ones only theirs
  added. A variant of the base version that only one side edited, such as its comment, takes
  that side's lines. One that ours no longer has, because its lines moved to another file, stays
  out when theirs leaves it alone. One that theirs removes, that only ours removes and theirs
  edits, or that both edited differently, is a conflict.
  Everything outside the enum is still merged by git as text.
- A variant that theirs added with a number that another variant has takes the number after the
  highest one, including the numbers in the two files that start the destination's list. Once
  that number does not fit in the destination's set of capabilities, it takes the highest free
  number that does.

Ours is the commit that is already on the branch being rebased onto, in `git rebase` and in
`git merge-tree <onto> <commit>` alike, so a variant that has landed keeps its number. In a
rebase of several commits, ours also holds the earlier ones with the numbers this driver gave
them, so a variant of the base version whose number alone differs in ours is not a conflict.
Anything else is one, with git's conflict markers left in the file.

Git runs it from the worktree's top folder as `python3 <this file> %O %A %B %P %X`
(`vellum_tools.merge_drivers` sets that up). It writes the result into the `%A` file and exits
0, or 1 on a conflict. Standard library only: git runs this file alone, not through `vl`'s
environment.
"""

from __future__ import annotations

import re
import subprocess
import sys
from collections import Counter
from pathlib import Path

# The driver's name in .gitattributes and the repository's config.
NAME: str = "capability-numbers"
# This file, from the worktree's top folder, where git runs merge drivers.
SCRIPT: str = "tools/src/vellum_tools/capability_merge.py"
PREFIX_FILES: tuple[str, ...] = (
    "engine/crates/vellum_kernel/src/table/capability/kinds.rs",
    "engine/crates/vellum_kernel/src/table/capability/more_kinds.rs",
)
# The file whose `WORDS` says how many 64-bit words a set of capabilities has.
SET_FILE: str = "engine/crates/vellum_kernel/src/table/capability/set.rs"
WORDS: re.Pattern[str] = re.compile(r"^const WORDS: u32 = (\d+);$", re.MULTILINE)

# The line that opens the list, its variants, and the line that closes it. A branch from before
# the list was split still has the whole enum in this file.
ENUM: re.Pattern[str] = re.compile(
    r"(?P<head>.*^ *(?:pub enum Capability|with_first_capabilities!) \{\n)"
    r"(?P<body>.*?)(?P<tail>^ *\}\n.*)",
    re.MULTILINE | re.DOTALL,
)
# The line that ends a variant. The comments and attributes above it belong to it.
VARIANT: re.Pattern[str] = re.compile(r"^( *)([A-Z]\w*) = (\d+),$", re.MULTILINE)


class Conflict(Exception):
    """The two sides' changes need a person or an agent to merge them."""


def split(text: str) -> tuple[str, str, str]:
    """The file's text up to the enum's first variant, its variants, and the rest."""
    found = ENUM.fullmatch(text)
    if found is None:
        raise Conflict("a version has no list of capabilities")
    return found["head"], found["body"], found["tail"]


def variants(body: str) -> dict[str, str]:
    """The lines of each variant of the enum's body, by name, comments included."""
    found: dict[str, str] = {}
    start = 0
    for line in VARIANT.finditer(body):
        name = line[2]
        if name in found:
            raise Conflict(f"`{name}` is in the enum twice")
        found[name] = body[start : line.end() + 1]
        start = line.end() + 1
    if body[start:].strip():
        raise Conflict("the enum ends with lines that belong to no variant")
    return found


def unnumbered(variant: str) -> str:
    """A variant's lines without its number."""
    return VARIANT.sub(r"\1\2", variant)


def text_merge(base: Path, ours: Path, theirs: Path, shown: str) -> tuple[str, bool]:
    """Git's text merge of three files, and whether it is free of conflicts."""
    labels = [
        part
        for side in ("ours", "base", "theirs")
        for part in ("-L", f"{shown} ({side})")
    ]
    done = subprocess.run(
        ["git", "merge-file", "-p", *labels, str(ours), str(base), str(theirs)],
        capture_output=True,
        check=False,
    )
    # The exit status is the number of conflicts, up to 127, and higher for an error.
    if done.returncode > 127 or done.returncode < 0:
        raise OSError(done.stderr.decode("utf-8", "replace").strip())
    return done.stdout.decode("utf-8"), done.returncode == 0


def number(variant: str) -> str:
    """A variant's number."""
    return VARIANT.findall(variant)[0][2]


def numbered(variant: str, new: str) -> str:
    """A variant's lines with the number `new`."""
    return VARIANT.sub(rf"\1\2 = {new},", variant)


def merge_enum(base: str, ours: str, theirs: str) -> str:
    """Ours' variants and then those only theirs added, from the enum's three bodies."""
    old, mine, other = (variants(body) for body in (base, ours, theirs))
    for name, was in old.items():
        if name not in other:
            raise Conflict(f"the change being applied removes `{name}`")
        if number(other[name]) != number(was):
            raise Conflict(f"the change being applied renumbers `{name}`")
        edit = unnumbered(other[name])
        if edit == unnumbered(was):
            continue
        if name not in mine:
            raise Conflict(f"`{name}` was removed or moved, and is edited here")
        if unnumbered(mine[name]) not in (unnumbered(was), edit):
            raise Conflict(f"both sides edit `{name}`")
        mine[name] = numbered(other[name], number(mine[name]))
    for name in mine.keys() & other.keys() - old.keys():
        if unnumbered(mine[name]) != unnumbered(other[name]):
            raise Conflict(f"both sides add a different `{name}`")
    added = [
        text for name, text in other.items() if name not in mine and name not in old
    ]
    return "".join([*mine.values(), *added])


def prefix_numbers(revision: str) -> list[int]:
    """The numbers in the destination's other capability files, even in a tree Git never checked out."""
    done = subprocess.run(
        [
            "git",
            "grep",
            "--no-color",
            "-h",
            "-E",
            " = [0-9]+,$",
            revision,
            "--",
            *PREFIX_FILES,
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    if done.returncode not in (0, 1):
        raise Conflict(
            f"cannot read capability numbers from {revision}: {done.stderr.strip()}"
        )
    return [int(match[3]) for match in VARIANT.finditer(done.stdout)]


def number_limit(revision: str) -> int:
    """The limit that the destination's capability numbers are below."""
    done = subprocess.run(
        ["git", "show", f"{revision}:{SET_FILE}"],
        capture_output=True,
        text=True,
        check=False,
    )
    found = WORDS.search(done.stdout)
    if done.returncode != 0 or found is None:
        raise Conflict(f"cannot read `WORDS` from {revision}:{SET_FILE}")
    return int(found[1]) * 64


def free_number(taken: Counter[int], limit: int) -> int:
    """The number after the highest one, or the highest free one once that does not fit."""
    after = max(taken) + 1
    if after < limit:
        return after
    free = set(range(limit)) - taken.keys()
    if not free:
        raise Conflict(
            f"every capability number below {limit} is taken: raise `WORDS` in {SET_FILE}"
        )
    return max(free)


def renumber(body: str, added: set[str], prefix: list[int], limit: int) -> str:
    """The enum's body with each variant of `added` whose number is taken given a free one
    below `limit`."""
    numbers = {
        name: int(VARIANT.findall(v)[0][2]) for name, v in variants(body).items()
    }
    taken = Counter(prefix)
    taken.update(numbers.values())
    for name in numbers:
        if name in added and taken[numbers[name]] > 1:
            taken[numbers[name]] -= 1
            numbers[name] = free_number(taken, limit)
            taken[numbers[name]] += 1
    twice = [name for name, number in numbers.items() if taken[number] > 1]
    if twice:
        raise Conflict(f"{' and '.join(f'`{n}`' for n in twice)} have one number")
    return VARIANT.sub(lambda line: f"{line[1]}{line[2]} = {numbers[line[2]]},", body)


def merge(base: Path, ours: Path, theirs: Path, shown: str, revision: str) -> str:
    """The merged text of the file from its three versions. Raises `Conflict`."""
    old, mine, other = (
        split(p.read_text(encoding="utf-8")) for p in (base, ours, theirs)
    )
    text, clean = text_merge(base, ours, theirs, shown)
    if clean:
        head, body, tail = split(text)
    else:
        body = merge_enum(old[1], mine[1], other[1])
        # With the base version's enum in all three, only the rest of the file can conflict.
        ours.write_text(mine[0] + old[1] + mine[2], encoding="utf-8", newline="\n")
        theirs.write_text(other[0] + old[1] + other[2], encoding="utf-8", newline="\n")
        text, clean = text_merge(base, ours, theirs, shown)
        if not clean:
            raise Conflict("both sides changed the same lines outside the enum")
        head, _, tail = split(text)
    known = variants(old[1]).keys() | variants(mine[1]).keys()
    added = variants(other[1]).keys() - known
    numbers = prefix_numbers(revision)
    return head + renumber(body, added, numbers, number_limit(revision)) + tail


def main(argv: list[str]) -> int:
    """Git's call: `%O %A %B [%P [%X]]`. Writes the merge into the `%A` file and returns 0, or on a
    conflict leaves git's text merge with conflict markers there and returns 1."""
    base, ours, theirs = (Path(a) for a in argv[:3])
    shown = argv[3] if len(argv) > 3 else "capability.rs"
    # Git before 2.44 leaves %X unexpanded. HEAD is the destination for a normal rebase.
    revision = argv[4] if len(argv) > 4 and argv[4] != "%X" else "HEAD"
    before = ours.read_bytes(), theirs.read_bytes()
    try:
        merged = merge(base, ours, theirs, shown, revision)
        status = 0
    except Conflict as conflict:
        print(f"{NAME}: {shown}: {conflict}", file=sys.stderr)
        ours.write_bytes(before[0])
        theirs.write_bytes(before[1])
        merged, _ = text_merge(base, ours, theirs, shown)
        status = 1
    ours.write_text(merged, encoding="utf-8", newline="\n")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
