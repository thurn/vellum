"""Set planning uses first printings and reprints, typed drafting gaps and sentence fallback."""

import argparse
import gzip
import hashlib
import json
import shlex
from collections.abc import Callable
from pathlib import Path

import pytest

from vellum_tools import (
    card,
    card_files,
    card_header,
    card_store,
    catalogs,
    paths,
    phase_data,
    scryfall,
    set_plan,
)
from vellum_tools.card_ingest import marker
from vellum_tools.card_ingest.report import Report

Json = card_store.Json


def spell(name: str, text: str, **fields: object) -> Json:
    return {
        "name": name,
        "first_set": "ths",
        "layout": "normal",
        "faces": [{"name": name, "type_line": "Instant", "oracle_text": text}],
        **fields,
    }


def translation(text: str, effect: Json) -> Json:
    return {
        "oracle_text": text,
        "abilities": [{"kind": "Spell", "description": text, "effect": effect}],
    }


def test_list_and_plan_partition_a_sets_first_printings(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    built = spell("Built", "Draw a card.")
    records: list[Json] = [
        built,
        spell("Exact draft", "Scry 1."),
        spell("Landed draft", "Scry 1."),
        spell("Near clause", "Draw two cards."),
        spell("Tokens A", "Create a Cat token."),
        spell("Tokens B", "Create a Bird token."),
        spell("Unparsed", "Scry 2."),
        spell("No shape", "", layout="flip"),
        spell("Census gap", "Sample keyword.", keywords=["Sample Keyword"]),
        spell("Old printing", "Draw a card.", first_set="lea", oracle_id="old"),
        spell("Elsewhere", "Draw a card.", first_set="lea", oracle_id="elsewhere"),
        {
            "name": "Store",
            "first_set": "ths",
            "layout": "normal",
            "faces": [
                {"name": "Store", "type_line": "Creature", "oracle_text": "Flying"}
            ],
        },
    ]
    store = tmp_path / "store"
    card_store.write(
        store,
        [
            *(card_store.line("card", str(row["name"]), row) for row in records),
            card_store.line("card", "Alias", {"alias": "Built"}),
            card_store.line("token", "Token", spell("Token", "")),
        ],
    )
    folder = tmp_path / "cards" / "group" / "ths"
    folder.mkdir(parents=True)
    (folder / "built.rs").touch()
    (folder / "landed_draft.rs").write_text(
        marker.stamp(f"{card_header.END}\npub static CARD: CardDef = x;\n")
    )
    sources = card.Sources(store=store, cards=tmp_path / "cards")
    bulk = tmp_path / "default_cards.jsonl.gz"
    rows = [
        {"set": "ths", "oracle_id": "old"},
        {"set": "lea", "oracle_id": "elsewhere", "reprint": {"set": "ths"}},
    ]
    with gzip.open(bulk, "wt", encoding="utf-8") as out:
        out.writelines(json.dumps(row, separators=(",", ":")) + "\n" for row in rows)
    monkeypatch.setattr(scryfall, "bulk_file", lambda kind: bulk)

    assert set_plan.run_list(argparse.Namespace(codes=["THS"]), sources) == 0
    listing = dict(row.split("\t") for row in capsys.readouterr().out.splitlines())
    assert len(listing) == 11, "the set's ten first printings and its one reprint"
    assert listing["Landed draft"] == "Phase draft"
    assert listing["Old printing"] == "unwritten"
    assert listing["Built"] == "implemented"
    assert listing["Store"] == "store"
    assert listing["Exact draft"] == "unwritten"

    (tmp_path / "census.json").write_text(
        json.dumps(
            {
                "uncovered": [
                    {"kind": "keyword:SampleKeyword"},
                    {"kind": "keyword:Flying"},
                ]
            }
        )
    )
    (tmp_path / "phase").mkdir()
    (tmp_path / "phase" / "vellum-draft-results.json").write_text(
        json.dumps(
            {
                "cohorts": {
                    "sample": {
                        "cards": {
                            "Exact draft": {
                                "drafted": True,
                                "compiled": True,
                                "exact": False,
                            }
                        }
                    }
                }
            }
        )
    )
    monkeypatch.setattr(paths, "cache_root", lambda: tmp_path)
    monkeypatch.setattr(phase_data, "read_gaps", lambda: {"unparsed"})
    monkeypatch.setattr(
        phase_data,
        "read",
        lambda: {
            "exact draft": translation(
                "Scry 1.", {"type": "Scry", "count": {"type": "Fixed", "value": 1}}
            ),
            "landed draft": translation(
                "Scry 1.", {"type": "Scry", "count": {"type": "Fixed", "value": 1}}
            ),
            "tokens a": translation(
                "Create a Cat token.", {"type": "SampleTokenEffect"}
            ),
            "tokens b": translation(
                "Create a Bird token.", {"type": "SampleTokenEffect"}
            ),
            "unparsed": translation(
                "Scry 2.", {"type": "Scry", "count": {"type": "Fixed", "value": 2}}
            ),
        },
    )
    asked = argparse.Namespace(code="THS", beads=True, measured=[])
    assert set_plan.run_plan(asked, sources) == 0
    result = json.loads((tmp_path / "set-plan-ths.json").read_text())
    assert result["implemented"] == ["Built"]
    assert result["landed_drafts"] == ["Landed draft"], "a card nobody need write"
    assert result["tiers"] == {
        "store": ["Store"],
        "drafted": ["Exact draft"],
        "composed": ["Near clause", "Old printing"],
        "vocabulary": ["Tokens A", "Tokens B", "Unparsed"],
        "mechanism": ["Census gap", "No shape"],
    }
    assert [
        (group["kind"], group["label"], group["cards"])
        for group in result["vocabulary"]
    ] == [
        ("phase", "effect:SampleTokenEffect", ["Tokens A", "Tokens B"]),
        ("sentence", "scry 2.", ["Unparsed"]),
    ]
    assert result["draft_audit"] == {
        "checked": 1,
        "drafted": 1,
        "compiled": 1,
        "exact": 0,
    }

    output = capsys.readouterr()
    commands = [shlex.split(line) for line in output.out.splitlines()]
    assert all(command[:2] == ["tk", "create"] for command in commands)
    assert [command[-1] for command in commands] == [
        "tier:high",
        "tier:high",
        "tier:light",
        "tier:light",
    ]
    assert "Largest vocabulary groups" in output.err

    # Nothing has measured the draft yet, so it is listed for `just card ingest --manifest`.
    assert result["drafts"] is None
    manifest = tmp_path / "set-plan-ths-unmeasured.json"
    assert json.loads(manifest.read_text()) == ["Exact draft"]

    # A draft that passed is ingested, and no ticket asks anyone to write it.
    pin = json.loads(phase_data.PIN.read_text())["card_data_hash"]
    report = Report([], pin, True, complete=True)
    report.add("Exact draft")
    report.settle(["Exact draft"], "passed")
    report.write(tmp_path / "measured.json")
    asked.measured = [tmp_path / "measured.json"]
    assert set_plan.run_plan(asked, sources) == 0
    result = json.loads((tmp_path / "set-plan-ths.json").read_text())
    assert result["drafts"]["passes"] == ["Exact draft"]
    assert not manifest.exists()
    commands = [shlex.split(line) for line in capsys.readouterr().out.splitlines()]
    [about] = [" ".join(c) for c in commands if "Exact draft" in " ".join(c)]
    assert "just card ingest --manifest" in about

    # So is one that only owes something.
    owing = Report([], pin, True, complete=True)
    owing.add("Exact draft")
    owing.debts["Exact draft"] = [
        {"outcome": "generated", "bucket": "generated:Amount"}
    ]
    owing.settle(["Exact draft"], "passed")
    owing.write(tmp_path / "measured.json")
    assert set_plan.run_plan(asked, sources) == 0
    result = json.loads((tmp_path / "set-plan-ths.json").read_text())
    assert result["drafts"]["provisional"] == {"Exact draft": ["proof"]}
    commands = [shlex.split(line) for line in capsys.readouterr().out.splitlines()]
    [about] = [" ".join(c) for c in commands if "Exact draft" in " ".join(c)]
    assert "just card ingest --manifest" in about

    asked.measured = [tmp_path / "absent.json"]
    assert set_plan.run_plan(asked, sources) == 1
    assert "absent.json" in capsys.readouterr().err


def test_one_listing_of_several_sets_reads_the_printings_and_files_once(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    faced: Json = {
        "name": "Front // Back",
        "first_set": "lea",
        "layout": "transform",
        "oracle_id": "front",
        "scryfall_id": "faced",
        "faces": [
            {"name": name, "type_line": "Creature", "oracle_text": "Scry 1."}
            for name in ("Front", "Back")
        ],
    }
    records: list[Json] = [
        spell("Shared", "Draw a card.", first_set="lea", oracle_id="shared"),
        faced,
        spell("Landed draft", "Scry 1."),
        spell("Newer", "Scry 2.", first_set="bng"),
    ]
    store = tmp_path / "store"
    card_store.write(
        store,
        [
            *(card_store.line("card", str(row["name"]), row) for row in records),
            card_store.line(
                "card", "Front", {"alias": "Front // Back", "scryfall_id": "faced"}
            ),
        ],
    )
    folder = tmp_path / "cards" / "group" / "lea"
    folder.mkdir(parents=True)
    (folder / "shared.rs").touch()
    (folder / "front.rs").touch()
    landed = tmp_path / "cards" / "group" / "ths"
    landed.mkdir()
    (landed / "landed_draft.rs").write_text(
        marker.stamp(f"{card_header.END}\npub static CARD: CardDef = x;\n")
    )
    sources: card.Sources = card.Sources(store=store, cards=tmp_path / "cards")
    bulk = tmp_path / "default_cards.jsonl.gz"
    rows: list[Json] = [
        {"set": "ths", "oracle_id": "shared"},
        {"set": "bng", "oracle_id": "shared"},
        {"set": "bng", "card_faces": [{"oracle_id": "front"}]},
    ]
    with gzip.open(bulk, "wt", encoding="utf-8") as out:
        out.writelines(json.dumps(row, separators=(",", ":")) + "\n" for row in rows)
    monkeypatch.setattr(scryfall, "bulk_file", lambda kind: bulk)

    def listing(*codes: str) -> tuple[int, list[str], str]:
        status = set_plan.run_list(argparse.Namespace(codes=list(codes)), sources)
        output = capsys.readouterr()
        return status, output.out.splitlines(), output.err

    alone = {code: listing(code) for code in ("ths", "bng", "none")}
    assert alone["ths"][1] == ["Landed draft\tPhase draft", "Shared\timplemented"]
    assert alone["bng"][1] == [
        "Front // Back\timplemented",
        "Newer\tunwritten",
        "Shared\timplemented",
    ]

    opened: Callable[..., object] = gzip.open
    census: Callable[..., dict[str, Path]] = card_files.implemented
    scans: list[object] = []
    censuses: list[object] = []

    def scan(path: Path, mode: str, **options: str) -> object:
        scans.append(path)
        return opened(path, mode, **options)

    def count(*args: Path) -> dict[str, Path]:
        censuses.append(args)
        return census(*args)

    monkeypatch.setattr(gzip, "open", scan)
    monkeypatch.setattr(card_files, "implemented", count)
    status, together, errors = listing("THS", "none", "bng")

    assert together == [
        f"{code}\t{row}" for code in ("ths", "bng") for row in alone[code][1]
    ]
    assert (status, errors) == (alone["none"][0], alone["none"][2])
    assert status == 1
    assert (len(scans), len(censuses)) == (1, 1)


def test_a_landed_draft_leaves_every_tier() -> None:
    shared = set_plan.Group("phase", "effect:Shared")
    alone = set_plan.Group("sentence", "scry 2.")
    plan = set_plan.Plan(
        tiers={
            "drafted": ["Drafted"],
            "composed": ["Composed", "Unwritten"],
            "vocabulary": ["Clause", "Waiting"],
            "mechanism": ["Blocked"],
        },
        vocabulary={
            shared: {"Clause": ["a"], "Waiting": ["b"]},
            alone: {"Clause": ["scry 2."]},
        },
        mechanisms={"Blocked": ["Custom rule"]},
    )
    plan.take_landed({"Drafted", "Composed", "Clause", "Blocked"})
    assert plan.landed_drafts == ["Blocked", "Clause", "Composed", "Drafted"]
    assert plan.tiers == {
        "drafted": [],
        "composed": ["Unwritten"],
        "vocabulary": ["Waiting"],
        "mechanism": [],
    }
    assert plan.vocabulary == {shared: {"Waiting": ["b"]}}
    assert plan.mechanisms == {}


@pytest.mark.parametrize(
    ("layout", "files", "written"),
    [
        ("flip", {"Front"}, True),
        ("flip", set[str](), False),
        ("split", {"Front // Back"}, True),
        ("split", {"Front"}, False),
    ],
)
def test_a_card_has_a_file_under_the_name_its_layout_is_known_by(
    layout: str, files: set[str], written: bool
) -> None:
    faces: list[Json] = [{"name": "Front"}, {"name": "Back"}]
    record: Json = {"name": "Front // Back", "layout": layout, "faces": faces}
    assert set_plan.has_file(record, files) is written


def test_a_blocker_that_a_written_card_has_does_not_block(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    bend: Json = {"keywords": ["Earthbend"]}
    records: list[Json] = [
        spell("Written", "Earthbend 4.", **bend),
        spell("Known keyword", "Earthbend 2.", **bend),
        spell("Inside a sentence", "Earthbend 1, then draw a card.", **bend),
        spell("Unknown keyword", "Airbend target creature.", keywords=["Airbend"]),
    ]
    store = tmp_path / "store"
    card_store.write(
        store, [card_store.line("card", str(row["name"]), row) for row in records]
    )
    folder = tmp_path / "cards" / "group" / "ths"
    folder.mkdir(parents=True)
    (folder / "written.rs").touch()
    sources = card.Sources(
        store=store,
        cards=tmp_path / "cards",
    )
    bulk = tmp_path / "default_cards.jsonl.gz"
    with gzip.open(bulk, "wt", encoding="utf-8") as out:
        out.write("")
    monkeypatch.setattr(scryfall, "bulk_file", lambda kind: bulk)
    monkeypatch.setattr(paths, "cache_root", lambda: tmp_path)
    monkeypatch.setattr(phase_data, "read_gaps", lambda: set[str]())
    monkeypatch.setattr(
        phase_data,
        "read",
        lambda: {
            "written": translation("Earthbend 4.", {"type": "SampleEffect"}),
            "inside a sentence": translation(
                "Earthbend 1, then draw a card.", {"type": "SampleEffect"}
            ),
            "known keyword": translation("Earthbend 2.", {"type": "SampleEffect"}),
            "unknown keyword": translation(
                "Airbend target creature.", {"type": "SampleEffect"}
            ),
        },
    )

    asked = argparse.Namespace(code="ths", beads=False, measured=[])
    assert set_plan.run_plan(asked, sources) == 0

    result = json.loads((tmp_path / "set-plan-ths.json").read_text())
    assert result["tiers"]["composed"] == ["Inside a sentence", "Known keyword"]
    assert result["tiers"]["vocabulary"] == ["Unknown keyword"]
    assert result["written_examples"] == {"effect:SampleEffect": "Written"}
    output = capsys.readouterr().out
    assert "effect:SampleEffect: Written" in output
    assert "can still lack vocabulary" in output


def test_keyword_abilities_are_checked_without_a_cached_census(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    catalog = tmp_path / "catalogs.json"
    catalog.write_text(
        json.dumps(
            {
                "catalogs": {
                    "keyword-abilities": [
                        "Missing Keyword",
                        "Afflict",
                        "Enchant",
                        "Flying",
                    ]
                }
            }
        )
    )
    monkeypatch.setattr(catalogs, "CATALOGS", catalog)
    vocabulary = tmp_path / "vocabulary"
    vocabulary.mkdir()
    (vocabulary / "ability.rs").write_text("""impl Ability {
    /// Afflict N.
    pub const fn afflict(n: u8) -> Ability { todo!() }
    /// An Aura spell.
    pub const fn spell() -> Ability { todo!() }
}
""")

    assert set_plan.missing_keywords(tmp_path, card.Sources(vocabulary=vocabulary)) == {
        "missingkeyword"
    }


def test_bead_commands_batch_twenty_cards_and_quote_shell_text() -> None:
    plan = set_plan.Plan()
    plan.tiers["drafted"] = [f"Card $(echo '{index}')" for index in range(21)]
    first, last = [shlex.split(line) for line in set_plan.bead_lines("ths", plan)]
    assert plan.tiers["drafted"][19] in first[first.index("--description") + 1]
    assert plan.tiers["drafted"][20] not in first[first.index("--description") + 1]
    assert plan.tiers["drafted"][20] in last[last.index("--description") + 1]


def test_bundled_coverage_seeds_an_empty_cache(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(paths, "cache_root", lambda: tmp_path)

    gaps = phase_data.read_gaps()

    assert isinstance(gaps, set)
    assert "mine security" in gaps
    assert "nykthos paragon" not in gaps
    release = json.loads(phase_data.PIN.read_text())["card_data_hash"]
    assert (tmp_path / "phase" / f"coverage-data-{release}.json").is_file()


def test_coverage_flags_gaps_in_the_pinned_release(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(paths, "cache_root", lambda: tmp_path)
    folder = tmp_path / "phase"
    folder.mkdir()
    coverage = folder / "coverage-data-release.json"
    coverage.write_text(
        json.dumps(
            {
                "card_data_hash": "release",
                "cards": [
                    {"card_name": "Unparsed", "supported": False, "gap_count": 1},
                    {"card_name": "Complete", "supported": True, "gap_count": 0},
                ],
            }
        )
    )
    pin = tmp_path / "pin.json"
    pin.write_text(
        json.dumps(
            {
                "card_data_hash": "release",
                "coverage_sha256": hashlib.sha256(coverage.read_bytes()).hexdigest(),
            }
        )
    )
    assert phase_data.read_gaps(pin) == {"unparsed"}
    coverage.write_text("{}")
    assert "differs from pinned Phase release" in str(phase_data.read_gaps(pin))


def test_an_older_release_cache_is_replaced(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(paths, "cache_root", lambda: tmp_path)
    folder = tmp_path / "phase"
    folder.mkdir()
    old = folder / "coverage-data-old.json"
    old.write_text("{}")

    assert isinstance(phase_data.read_gaps(), set)

    assert not old.exists()
