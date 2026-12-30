"""Makes one folder hold exactly another's files, for the count gate on a Linux host.

Run as a program under the count lock: `python3 source_mirror.py <incoming> <source>`. It does
what `rsync -rl --checksum --delete` does in the count VM (`vm_host.bench_source_script`), with
the standard library alone, because a cloud container has no rsync and may not be able to
install one. A file whose bytes are unchanged keeps its modification time, and a changed one gets
the current time even when it comes from an older commit. Cargo compares those times, so it
rebuilds exactly the crates whose sources differ from the last build.
"""

from __future__ import annotations

import filecmp
import os
import shutil
import subprocess
import sys
from pathlib import Path


def remove(path: Path) -> None:
    if path.is_dir() and not path.is_symlink():
        shutil.rmtree(path)
    else:
        path.unlink()


def same(incoming: Path, source: Path) -> bool:
    """Whether two files or links that are not directories hold the same thing."""
    if incoming.is_symlink() or source.is_symlink():
        return (
            incoming.is_symlink()
            and source.is_symlink()
            and incoming.readlink() == source.readlink()
        )
    return source.is_file() and filecmp.cmp(incoming, source, shallow=False)


def mirror(
    incoming: Path,
    source: Path,
    selected: dict[Path, set[str]] | None = None,
    *,
    seed: bool = False,
) -> None:
    """Update the mirror, or seed it with the file times of a restored build."""
    source.mkdir(parents=True, exist_ok=True)
    names = (
        (path.name for path in incoming.iterdir())
        if selected is None
        else iter(selected.get(incoming, ()))
    )
    wanted = {name: incoming / name for name in names}
    for old in list(source.iterdir()):
        if old.name not in wanted:
            remove(old)
    for name, new in wanted.items():
        old = source / name
        exists = old.exists() or old.is_symlink()
        if new.is_dir() and not new.is_symlink():
            if exists and (old.is_symlink() or not old.is_dir()):
                remove(old)
            mirror(new, old, selected, seed=seed)
        elif seed or not exists or not same(new, old):
            if exists:
                remove(old)
            copy = shutil.copy2 if seed else shutil.copy
            copy(new, old, follow_symlinks=False)


def checkout_files(root: Path, includes: tuple[str, ...]) -> list[Path]:
    listing = subprocess.run(
        [
            "git",
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--",
            *includes,
        ],
        cwd=root,
        capture_output=True,
        check=True,
    ).stdout
    files = []
    for name in sorted(set(listing.split(b"\0")) - {b""}):
        relative = Path(os.fsdecode(name))
        path = root / relative
        if path.is_symlink() or path.is_file():
            files.append(relative)
    return files


def mirror_checkout(
    root: Path, source: Path, includes: tuple[str, ...], *, seed: bool
) -> None:
    """Mirror tracked and unignored checkout files without writing an archive."""
    selected: dict[Path, set[str]] = {}
    for relative in checkout_files(root, includes):
        path = root / relative
        while path != root:
            names = selected.setdefault(path.parent, set())
            if path.name in names:
                break
            names.add(path.name)
            path = path.parent
    mirror(root, source, selected, seed=seed)


def main() -> None:
    incoming, source = map(Path, sys.argv[1:3])
    if len(sys.argv) == 3:
        mirror(incoming, source)
    else:
        mirror_checkout(
            incoming, source, tuple(sys.argv[4:]), seed=sys.argv[3] == "true"
        )


if __name__ == "__main__":
    main()
