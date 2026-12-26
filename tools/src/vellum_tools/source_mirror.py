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
import shutil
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


def mirror(incoming: Path, source: Path) -> None:
    """Changes `source` to hold what `incoming` holds, touching only what differs."""
    source.mkdir(parents=True, exist_ok=True)
    wanted = {path.name: path for path in incoming.iterdir()}
    for old in list(source.iterdir()):
        if old.name not in wanted:
            remove(old)
    for name, new in wanted.items():
        old = source / name
        exists = old.exists() or old.is_symlink()
        if new.is_dir() and not new.is_symlink():
            if exists and (old.is_symlink() or not old.is_dir()):
                remove(old)
            mirror(new, old)
        elif not exists or not same(new, old):
            if exists:
                remove(old)
            shutil.copy(new, old, follow_symlinks=False)


if __name__ == "__main__":
    mirror(Path(sys.argv[1]), Path(sys.argv[2]))
