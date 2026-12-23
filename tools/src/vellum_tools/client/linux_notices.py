"""The `copyright` file of the Linux `.deb`: Vellum's own license, and the license of each font and
Rust crate built into the launcher, which must accompany the binary they are compiled into.
"""

from __future__ import annotations

import re
from pathlib import Path
from typing import Any

HOMEPAGE = "https://playvellum.com"
_LICENSE_FILE: re.Pattern[str] = re.compile(
    r"(licen[cs]e|copying|notice|copyright|unlicense)", re.IGNORECASE
)
_RULE = "=" * 78


class MissingLicense(Exception):
    """A crate in the launcher has no license text to ship."""


def linked_packages(metadata: dict[str, Any], package: str) -> list[dict[str, Any]]:
    """The third-party packages that `package` needs at run time, from `cargo metadata`, sorted by
    name and version. Build and test dependencies are not in the binary, so they are left out.
    """
    packages = {p["id"]: p for p in metadata["packages"]}
    nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
    # Only a workspace package has no `source`.
    waiting = [
        i for i, p in packages.items() if p["name"] == package and p["source"] is None
    ]
    if not waiting:
        raise MissingLicense(f"cargo metadata has no workspace package {package}")
    seen: set[str] = set()
    while waiting:
        current = waiting.pop()
        if current in seen:
            continue
        seen.add(current)
        waiting += [
            dep["pkg"]
            for dep in nodes[current]["deps"]
            if any(kind["kind"] is None for kind in dep["dep_kinds"])
        ]
    linked = [packages[i] for i in seen if packages[i]["source"] is not None]
    return sorted(linked, key=lambda p: (p["name"], p["version"]))


def license_files(package: dict[str, Any]) -> list[Path]:
    """The license and notice files at the top of a crate's source, or in a folder of them there."""
    source = Path(package["manifest_path"]).parent
    found: set[Path] = set()
    for path in source.iterdir():
        if _LICENSE_FILE.match(path.name):
            found |= (
                {p for p in path.rglob("*") if p.is_file()} if path.is_dir() else {path}
            )
    if package.get("license_file"):
        found.add(source / package["license_file"])
    # A folder of source code can match too, such as a module named `license`.
    texts = sorted(p for p in found if p.suffix != ".rs")
    if not texts:
        raise MissingLicense(
            f"{package['name']} {package['version']} ships no license file"
        )
    return texts


def _read(path: Path) -> str:
    text = path.read_text(encoding="utf-8", errors="replace")
    return "\n".join(line.rstrip() for line in text.splitlines()).strip("\n")


def render(root: Path, metadata: dict[str, Any], package: str) -> str:
    """The whole file for the launcher `package` of the checkout at `root`. A license text that
    several crates share is printed once, under all their names."""
    sections = [
        f"Vellum\nSource: {HOMEPAGE}\nLicense: Apache-2.0\n\n"
        "Vellum's own code is under the Apache License, Version 2.0, printed below. The fonts\n"
        "and Rust crates built into /usr/bin/vellum are under their own licenses, which follow.\n"
        "All mana, tap, and card type symbol images are copyright Wizards of the Coast.\n"
        "Vellum is not affiliated with or endorsed by Wizards of the Coast.",
        _read(root / "NOTICE"),
        _read(root / "LICENSE"),
    ]
    for font in sorted(root.glob("client/crates/kit_base/fonts/*-OFL.txt")):
        sections.append(f"Font: {font.name.removesuffix('-OFL.txt')}\n\n{_read(font)}")
    packages = linked_packages(metadata, package)
    sections.append(
        "Rust crates\n\n"
        "The Rust standard library: MIT OR Apache-2.0\n"
        + "\n".join(
            f"{p['name']} {p['version']}: {p['license'] or 'see its license text'}"
            for p in packages
        )
    )
    users: dict[str, list[str]] = {}
    for p in packages:
        for path in license_files(p):
            names = users.setdefault(_read(path), [])
            name = f"{p['name']} {p['version']}"
            if name not in names:
                names.append(name)
    sections += [f"Used by: {', '.join(names)}\n\n{t}" for t, names in users.items()]
    return f"\n\n{_RULE}\n\n".join(sections) + "\n"
