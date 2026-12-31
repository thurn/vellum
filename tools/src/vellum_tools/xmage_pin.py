"""The XMage test ledgers against the XMage checkout at its pin: which entries are stale and
which tests have none. Only the Java is read, so nothing is built or played.
"""

from __future__ import annotations

from pathlib import Path
from typing import cast

from . import oracles, xmage_test_parse
from .card_store import Json
from .rulings import XMAGE_TESTS

# The test folders whose every test has an entry. A folder that is still being triaged is left
# out, so only its stale entries are reported.
COMPLETE = ("cards/rules", "cards/continuous", "cards/replacement", "cards/copy")


def pin_problems(ledgers: dict[str, dict[str, object]]) -> list[str]:
    """The stale entries of `ledgers`, keyed by the ledger's path, and the tests of the
    `COMPLETE` folders that they are missing. Empty without the XMage checkout at the pin.
    """
    checkout = oracles.checkout(oracles.XMAGE)
    tests = checkout / xmage_test_parse.TESTS
    commit = oracles.XMAGE.commit
    if not tests.is_dir() or oracles.head(checkout) != commit:
        return []
    complete = {
        f"{XMAGE_TESTS}/{Path(folder).name}.json": [
            path.relative_to(tests).as_posix()
            for path in sorted((tests / folder).rglob("*.java"))
        ]
        for folder in COMPLETE
    }
    paths_named = {key.split("::")[0] for ledger in ledgers.values() for key in ledger}
    hashes: dict[str, str] = {}
    for path in sorted(paths_named.union(*complete.values())):
        if (tests / path).is_file():
            source = (tests / path).read_text(encoding="utf-8")
            for record in xmage_test_parse.parse(source, path):
                hashes[record["id"]] = record["hash"]
    found: list[str] = []
    for name, ledger in ledgers.items():
        for key, entry in ledger.items():
            if key not in hashes:
                found.append(f"{name} {key}: no such test at XMage {commit[:12]}")
            elif (
                isinstance(entry, dict) and cast(Json, entry).get("hash") != hashes[key]
            ):
                found.append(f"{name} {key}: stale, the test's hash is {hashes[key]}")
    for name, files in complete.items():
        entries = ledgers.get(name, {})
        found.extend(
            f"{name}: missing an entry for {key}"
            for key in hashes
            if key.split("::")[0] in files and key not in entries
            # A test of a subfolder may be recorded in that subfolder's ledger.
            and key
            not in ledgers.get(
                f"{XMAGE_TESTS}/{Path(key.split('::')[0]).parent.name}.json", {}
            )
        )
    return found
