"""`just card xmage-tests` against a made-up checkout and player."""

from __future__ import annotations

import json
import sys
from collections.abc import Sequence
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import xmage_test_parse, xmage_tests
from vellum_tools.card_store import Json
from vellum_tools.xmage_test_format import Record

FOLDER = "cards/copy"
ID = f"{FOLDER}/SampleTest.java::"


class Folder:
    """A checkout with one test per name, and the report the player gives for each."""

    def __init__(self, root: Path) -> None:
        self.checkout: Path = root / "xmage"
        self.data: Path = root / "data"
        self.ledger: Path = root / "data" / "copy.json"
        self.reports: dict[str, Json] = {}

    def write(self, bodies: dict[str, str]) -> None:
        path = self.checkout / xmage_test_parse.TESTS / FOLDER / "SampleTest.java"
        path.parent.mkdir(parents=True, exist_ok=True)
        methods = "".join(
            f"@Test public void {name}() {{ {body} execute(); }}\n"
            for name, body in bodies.items()
        )
        path.write_text(
            f"public class SampleTest extends CardTestPlayerBase {{\n{methods}}}\n",
            encoding="utf-8",
        )

    def player(self, records: Sequence[Record]) -> list[Json]:
        return [
            {"id": r["id"], **self.reports[r["id"].split("::")[1]]} for r in records
        ]

    def run(self, *, add: bool) -> int:
        return xmage_tests.run(
            FOLDER,
            checkout=self.checkout,
            data=self.data,
            player=self.player,
            add=add,
        )

    def entries(self) -> dict[str, Json]:
        found: dict[str, Json] = json.loads(self.ledger.read_text(encoding="utf-8"))
        return {key.removeprefix(ID): value for key, value in found.items()}


@pytest.fixture
def folder(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Folder:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    (tmp_path / "cache").mkdir()
    return Folder(tmp_path)


def test_add_writes_only_new_entries_that_need_no_reading(
    folder: Folder, capsys: pytest.CaptureFixture[str]
) -> None:
    folder.write({"passing": "", "refused": "", "wrong": "", "pair": ""})
    folder.reports = {
        "passing": {"outcome": "agrees"},
        "refused": {"outcome": "unanswered", "reason": "Mode"},
        "wrong": {"outcome": "disagrees"},
        "pair": {"outcome": "agrees", "new_pair": True},
    }

    assert folder.run(add=False) == 1
    assert not folder.ledger.exists()
    capsys.readouterr()

    assert folder.run(add=True) == 1
    entries = folder.entries()
    assert entries.keys() == {"passing", "refused"}
    assert entries["passing"]["passes"] is True
    assert entries["refused"]["unsupported"] == "unanswered: Mode"
    said = capsys.readouterr().out
    assert f"{ID}wrong: disagrees" in said
    assert f"{ID}pair: agrees" in said


def test_add_keeps_unchanged_judgements_and_updates_its_own(folder: Folder) -> None:
    folder.write({"judged": "", "fixed": ""})
    folder.reports = {
        "judged": {"outcome": "disagrees"},
        "fixed": {"outcome": "unanswered", "reason": "Mode"},
    }
    folder.run(add=True)
    ledger = json.loads(folder.ledger.read_text(encoding="utf-8"))
    hashes = {
        record["id"]: record["hash"]
        for record in xmage_test_parse.folder(folder.checkout, FOLDER)
    }
    ledger[f"{ID}judged"] = {"hash": hashes[f"{ID}judged"], "harness": "misread"}
    folder.ledger.write_text(json.dumps(ledger), encoding="utf-8")
    folder.reports = {
        "judged": {"outcome": "agrees"},
        "fixed": {"outcome": "agrees"},
    }

    assert folder.run(add=True) == 0
    entries = folder.entries()
    assert entries["judged"]["harness"] == "misread"
    assert entries["fixed"]["passes"] is True


def test_stale_entries_are_reported_until_they_are_redone(folder: Folder) -> None:
    folder.write({"judged": "", "gone": ""})
    folder.reports = {
        "judged": {"outcome": "agrees"},
        "gone": {"outcome": "agrees"},
    }
    assert folder.run(add=True) == 0
    ledger = json.loads(folder.ledger.read_text(encoding="utf-8"))
    judged = f"{ID}judged"
    ledger[judged] = {"hash": ledger[judged]["hash"], "failing": "symptom"}
    folder.ledger.write_text(json.dumps(ledger), encoding="utf-8")

    # XMage changed one test and dropped the other.
    folder.write({"judged": "setLife(playerA, 3);"})
    folder.reports = {"judged": {"outcome": "disagrees"}}
    assert folder.run(add=False) == 1
    assert folder.run(add=True) == 1
    assert folder.entries() == {"judged": ledger[judged]}

    folder.reports = {"judged": {"outcome": "agrees"}}
    assert folder.run(add=True) == 0
    assert folder.entries()["judged"]["passes"] is True


def test_a_subfolder_ledger_records_its_tests_for_the_folder_above(
    folder: Folder,
) -> None:
    folder.write({"judged": ""})
    folder.reports = {"judged": {"outcome": "agrees"}}
    assert folder.run(add=True) == 0
    above = folder.data / "cards.json"

    def check(*, add: bool) -> int:
        return xmage_tests.run(
            "cards",
            checkout=folder.checkout,
            data=folder.data,
            player=folder.player,
            add=add,
        )

    assert check(add=False) == 0
    assert check(add=True) == 0
    assert not above.exists() or json.loads(above.read_text(encoding="utf-8")) == {}

    # XMage changed the test, so the subfolder's entry no longer counts.
    folder.write({"judged": "setLife(playerA, 3);"})
    folder.reports = {"judged": {"outcome": "disagrees"}}
    assert check(add=False) == 1


def test_a_test_that_kills_the_player_does_not_stop_the_others(tmp_path: Path) -> None:
    if sys.platform == "win32":
        pytest.skip("Windows cannot run a script as the player")
    binary = tmp_path / "player"
    binary.write_text(
        f"""#!{sys.executable}
import json, sys
for line in sys.stdin:
    record = json.loads(line)
    if record["id"].startswith("crash"):
        sys.exit(101)
    print(json.dumps({{"id": record["id"], "outcome": "agrees"}}), flush=True)
""",
        encoding="utf-8",
    )
    binary.chmod(0o755)
    records = [cast(Record, {"id": i}) for i in ("crash1", "crash2", "fine")]

    reports = xmage_tests.play(binary, records)

    assert [r["outcome"] for r in reports] == ["panicked", "panicked", "agrees"]
