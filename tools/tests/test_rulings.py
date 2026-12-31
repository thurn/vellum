"""Read and check a ledger against a synthetic Scryfall cache."""

import argparse
import gzip
import json
from dataclasses import replace
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import (
    card,
    card_store,
    oracles,
    rulings,
    set_groups,
    xmage_test_parse,
)

CARD = "Tundra"
FIRST: card_store.Json = {
    "oracle_id": "tundra",
    "published_at": "2024-01-02",
    "comment": "A first ruling.",
}
SECOND: card_store.Json = {**FIRST, "comment": "A different ruling on the same day."}
OTHER: card_store.Json = {
    "oracle_id": "bolt",
    "published_at": "2024-01-03",
    "comment": "A ruling for an unlisted card.",
}


def entry(ruling: card_store.Json, **evidence: object) -> card_store.Json:
    date, digest = rulings.key(ruling)
    return {"published_at": date, "hash": digest, **evidence}


@pytest.fixture
def inputs(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> tuple[card.Sources, Path, Path]:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    bulk = tmp_path / "cache" / "scryfall" / "rulings.jsonl.gz"
    bulk.parent.mkdir(parents=True)
    with gzip.open(bulk, "wt", encoding="utf-8") as out:
        out.writelines(
            json.dumps(ruling) + "\n" for ruling in (FIRST, SECOND, FIRST, OTHER)
        )

    store = tmp_path / "cards.tsv"
    record: card_store.Json = {
        "name": CARD,
        "oracle_id": "tundra",
        "first_set": "lea",
        "faces": [{"name": CARD}],
    }
    bolt: card_store.Json = {
        "name": "Lightning Bolt",
        "oracle_id": "bolt",
        "first_set": "lea",
        "faces": [{"name": "Lightning Bolt"}],
    }
    card_store.write(
        store, [card_store.line("card", str(r["name"]), r) for r in (record, bolt)]
    )
    sources = card.Sources(
        store=store, cards=tmp_path / "cards", ledger=tmp_path / "ledger.json"
    )
    card_path = set_groups.SetGroups().card_path(record, sources.cards)
    card_path.parent.mkdir(parents=True)
    card_path.write_text(
        """// Scenario::new("commented out")
const LIVE: Scenario = Scenario::new(
    "ordinary scenario",
);
const RENAMED: Scenario = BASE.titled(r#"renamed "scenario""#);
const fn sample(name: &'static str) -> Scenario { Scenario::new(name) }
const CUSTOM: Scenario = sample("scenario from a builder");
""",
        encoding="utf-8",
    )
    library = tmp_path / "library"
    library.mkdir()
    (library / "mana.rs").write_text(
        'Scenario::new("in the rules library")', encoding="utf-8"
    )
    return sources, bulk, library


def test_check_resolves_scenarios_and_checks_only_listed_cards(
    inputs: tuple[card.Sources, Path, Path],
) -> None:
    sources, bulk, library = inputs
    sources.ledger.write_text(
        json.dumps(
            {
                CARD: [
                    entry(
                        FIRST,
                        scenario=[
                            "ordinary scenario",
                            'renamed "scenario"',
                            "scenario from a builder",
                            "in the rules library",
                        ],
                    ),
                    entry(SECOND, covered="Modification::SetLandTypeWords"),
                ]
            }
        ),
        encoding="utf-8",
    )
    assert (
        rulings.audit(sources.ledger, bulk, sources.store, sources.cards, library) == []
    )


def test_check_reports_missing_and_stale_rulings_and_scenarios(
    inputs: tuple[card.Sources, Path, Path],
) -> None:
    sources, bulk, library = inputs
    sources.ledger.write_text(
        json.dumps(
            {
                CARD: [
                    entry(FIRST, scenario=["commented out", "removed scenario"]),
                    entry(OTHER, untestable=""),
                ]
            }
        ),
        encoding="utf-8",
    )
    errors = rulings.audit(sources.ledger, bulk, sources.store, sources.cards, library)
    assert len(errors) == 5
    assert any(
        rulings.key(SECOND)[1] in line and "has no entry" in line for line in errors
    )
    assert any(
        rulings.key(OTHER)[1] in line and "matches no ruling" in line for line in errors
    )
    assert any("missing scenario 'commented out'" in line for line in errors)
    assert any("missing scenario 'removed scenario'" in line for line in errors)
    assert any("needs an untestable reason" in line for line in errors)


def test_covered_must_name_vocabulary_or_library_scenario(
    inputs: tuple[card.Sources, Path, Path],
) -> None:
    sources, bulk, library = inputs
    sources.ledger.write_text(
        json.dumps(
            {
                CARD: [
                    entry(FIRST, covered="in the rules library"),
                    entry(SECOND, covered="ordinary scenario"),
                ]
            }
        ),
        encoding="utf-8",
    )
    (error,) = rulings.audit(
        sources.ledger, bulk, sources.store, sources.cards, library
    )
    assert "unknown vocabulary entry or library scenario 'ordinary scenario'" in error


@pytest.mark.parametrize(
    ("entries", "message"),
    [
        (
            [entry(FIRST, covered="example"), entry(FIRST, untestable="example")],
            "listed twice",
        ),
        ([entry(FIRST, scenario=["example"], covered="example")], "exactly one"),
    ],
)
def test_check_rejects_ambiguous_entries(entries: object, message: str) -> None:
    with pytest.raises(ValueError, match=message):
        rulings.indexed(entries)


def test_command_reports_and_appends_only_missing_entries(
    inputs: tuple[card.Sources, Path, Path], capsys: pytest.CaptureFixture[str]
) -> None:
    sources, _, _ = inputs
    original = entry(FIRST, scenario=["ordinary scenario"])
    sources.ledger.write_text(json.dumps({CARD: [original]}), encoding="utf-8")
    args = ruling_args("tundra")
    assert card.run_rulings(args, sources) == 0
    shown = capsys.readouterr().out
    assert "A first ruling. [scenario: ordinary scenario]" in shown
    assert "A different ruling on the same day. [unrecorded]" in shown
    assert shown.count("A first ruling.") == 1

    args.add = True
    assert card.run_rulings(args, sources) == 0
    assert "[untestable (unfinished)]" in capsys.readouterr().out
    assert json.loads(sources.ledger.read_text()) == {
        CARD: [original, entry(SECOND, untestable="")]
    }
    snapshot = sources.ledger.read_bytes()
    assert card.run_rulings(args, sources) == 0
    assert sources.ledger.read_bytes() == snapshot


def test_step_logs_missing_cache(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path))
    assert rulings.step() == 0
    assert "rulings: skipped:" in capsys.readouterr().out


def test_groups_key_ignores_the_cards_name_and_respects_coverage(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from vellum_tools.card_ingest import marker

    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    store = tmp_path / "cards.tsv"
    records: list[card_store.Json] = []
    for n in ("Alpha", "Beta", "Gamma"):
        records.append(
            {
                "name": n,
                "oracle_id": n.lower(),
                "first_set": "lea",
                "faces": [{"name": n}],
            }
        )
    card_store.write(
        store, [card_store.line("card", str(r["name"]), r) for r in records]
    )
    bulk = tmp_path / "rulings.jsonl"
    shared = "{} can't be countered."
    rows: list[card_store.Json] = [
        {
            "oracle_id": "alpha",
            "published_at": "2024-01-01",
            "comment": shared.format("Alpha"),
        },
        {
            "oracle_id": "beta",
            "published_at": "2024-02-02",
            "comment": shared.format("Beta"),
        },
        {
            "oracle_id": "gamma",
            "published_at": "2024-03-03",
            "comment": "Only Gamma has this.",
        },
    ]
    bulk.write_text("".join(json.dumps(r) + "\n" for r in rows), encoding="utf-8")
    monkeypatch.setattr(
        marker,
        "drafts",
        lambda *_: {n: tmp_path / n for n in ("Alpha", "Beta", "Gamma")},
    )
    ledger = tmp_path / "ledger.json"
    result = rulings.groups(bulk, ledger, tmp_path / "groups.json", store)
    assert (result["rulings"], result["groups"], result["covered_rulings"]) == (3, 2, 0)
    assert result["single_card_rulings"] == 1
    first = cast(list[card_store.Json], result["uncovered"])[0]
    assert (first["count"], first["text"]) == (2, "~ can't be countered.")
    assert first["key"] == rulings.group_key(rows[0], ["Alpha"])
    assert first["key"] == rulings.group_key(rows[1], ["Beta"])

    (tmp_path / "groups.json").write_text(
        json.dumps({first["key"]: {"text": first["text"], "untestable": "why"}}),
        encoding="utf-8",
    )
    covered = rulings.groups(bulk, ledger, tmp_path / "groups.json", store)
    assert covered["covered_rulings"] == 2
    assert [g["count"] for g in cast(list[card_store.Json], covered["uncovered"])] == [
        1
    ]


def test_group_entries_are_checked() -> None:
    bad: dict[str, card_store.Json] = {
        "abc": {"text": "x", "untestable": "y"},
        "0123456789ab": {"text": "x", "covered": "no such scenario"},
        "ba9876543210": {"text": "x"},
    }
    found = rulings.group_problems(bad, set())
    assert len(found) == 3
    assert (
        rulings.group_problems(
            {"0123456789ab": {"text": "x", "covered": "known"}}, {"known"}
        )
        == []
    )


def ruling_args(*words: str) -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    card.register(parser.add_subparsers())
    return parser.parse_args(["card", "rulings", *words])


@pytest.mark.parametrize(
    ("evidence", "message"),
    [
        (
            {
                "failing": "Vellum leaves the spell on the stack, but the rule removes it."
            },
            "",
        ),
        ({"waiting": ["Lightning Bolt", "Tundra"]}, ""),
        ({"unconfirmed": "The sources disagree."}, ""),
        ({"failing": " "}, "needs a failing reason"),
        ({"unconfirmed": 1}, "needs an unconfirmed reason"),
        ({"waiting": []}, "needs a nonempty waiting list"),
        ({"waiting": "Tundra"}, "needs a nonempty waiting list"),
        ({"waiting": ["tundra"]}, "not a full card name"),
        ({"waiting": ["Unknown Card"]}, "not a full card name"),
    ],
    ids=[
        "failing",
        "waiting",
        "unconfirmed",
        "empty-failure",
        "invalid-unconfirmed",
        "empty-waiting",
        "invalid-waiting",
        "wrong-case",
        "unknown-card",
    ],
)
def test_ruling_evidence_kinds(
    inputs: tuple[card.Sources, Path, Path], evidence: dict[str, object], message: str
) -> None:
    sources, bulk, library = inputs
    sources.ledger.write_text(
        json.dumps(
            {CARD: [entry(FIRST, **evidence), entry(SECOND, untestable="A reason.")]}
        ),
        encoding="utf-8",
    )
    errors = rulings.audit(sources.ledger, bulk, sources.store, sources.cards, library)
    if message:
        assert len(errors) == 1 and message in errors[0]
    else:
        assert errors == []


def test_unlisted_prioritizes_decks_and_excludes_listed_cards(
    inputs: tuple[card.Sources, Path, Path],
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    sources, _, _ = inputs
    decks = tmp_path / "decks"
    decks.mkdir()
    (decks / "test.txt").write_text("4 Tundra\n", encoding="utf-8")
    sources = replace(sources, decks=decks)
    with card_store.Store(sources.store) as store:
        bolt = store.card("Lightning Bolt")
        assert bolt is not None
        set_groups.SetGroups().card_path(bolt, sources.cards).touch()

    sources.ledger.write_text("{}", encoding="utf-8")
    assert card.run_rulings(ruling_args("--unlisted", "1"), sources) == 0
    assert capsys.readouterr().out.splitlines() == ["Tundra: 2 rulings"]
    assert card.run_rulings(ruling_args("--unlisted"), sources) == 0
    assert capsys.readouterr().out.splitlines() == [
        "Tundra: 2 rulings",
        "Lightning Bolt: 1 ruling",
    ]

    sources.ledger.write_text(
        json.dumps({CARD: [entry(FIRST, untestable="A reason.")]}), encoding="utf-8"
    )
    assert card.run_rulings(ruling_args("--unlisted"), sources) == 0
    assert capsys.readouterr().out.splitlines() == ["Lightning Bolt: 1 ruling"]


def test_weak_batches_resume_after_the_last_card_and_filter_evidence(
    inputs: tuple[card.Sources, Path, Path], capsys: pytest.CaptureFixture[str]
) -> None:
    sources, bulk, library = inputs
    sources = replace(sources, library=library)
    extra = [
        {**FIRST, "comment": "Library coverage."},
        {**FIRST, "comment": "Waiting on a file."},
        {**FIRST, "comment": "Unconfirmed outcome."},
        {**FIRST, "comment": "Untestable ruling."},
    ]
    with gzip.open(bulk, "at", encoding="utf-8") as out:
        out.writelines(json.dumps(ruling) + "\n" for ruling in extra)
    sources.ledger.write_text(
        json.dumps(
            {
                CARD: [
                    entry(FIRST, covered="Modification::SetLandTypeWords"),
                    entry(SECOND, waiting=[CARD]),
                    entry(extra[0], covered="in the rules library"),
                    entry(extra[1], waiting=["Lightning Bolt"]),
                    entry(extra[2], unconfirmed="An unsettled outcome."),
                    entry(extra[3], untestable="An untestable outcome."),
                ],
                "Lightning Bolt": [entry(OTHER, untestable="A reason.")],
            }
        ),
        encoding="utf-8",
    )
    assert card.run_rulings(ruling_args("--weak", "1"), sources) == 0
    assert capsys.readouterr().out.splitlines()[-1] == "Last card: Lightning Bolt"
    assert (
        card.run_rulings(
            ruling_args("--weak", "1", "--after", "Lightning Bolt"), sources
        )
        == 0
    )
    shown = capsys.readouterr().out.splitlines()
    assert len(shown) == 4
    assert "A first ruling. [covered: Modification::SetLandTypeWords]" in shown[0]
    assert "A different ruling on the same day. [waiting: Tundra]" in shown[1]
    assert "Untestable ruling. [untestable: An untestable outcome.]" in shown[2]
    assert shown[3] == "Last card: Tundra"
    assert card.run_rulings(ruling_args("--weak", "--after", "Tundra"), sources) == 0
    assert capsys.readouterr().out == ""


@pytest.mark.parametrize(
    ("reason", "refused"),
    [
        ("Vellum plays only two-player games.", True),
        ("Scenarios support two seats.", True),
        ("Vellum does not support the Commander variant.", True),
        ("Vellum plays two-player games, so no teammate can attack.", False),
        ("The scenario cannot show an order that nobody sees.", False),
    ],
)
def test_a_ruling_is_not_untestable_because_games_have_two_players(
    reason: str, refused: bool
) -> None:
    ruling = entry(FIRST, untestable=reason)
    pinned = frozenset({(CARD, str(ruling["hash"]))})
    ledger: dict[str, object] = {CARD: [ruling]}
    found = rulings.two_player_problems(ledger, frozenset())
    assert [("three-seat scenario" in line) for line in found] == [True] * refused
    # A pinned ruling passes while it still gives that reason, and must be removed after.
    stale = rulings.two_player_problems(ledger, pinned)
    assert ["remove it" in line for line in stale] == [True] * (not refused)


@pytest.fixture(autouse=True)
def no_xmage_checkout(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """Tests write their own ledgers, which the machine's XMage checkout must not judge."""
    monkeypatch.setattr(oracles, "checkout", lambda _: tmp_path / "no-checkout")


@pytest.mark.parametrize(
    ("entry", "message"),
    [
        ({"passes": True}, None),
        ({"scenario": ["in the library"], "bug": True}, None),
        ({"scenario": ["in a card file"]}, None),
        ({"disputed": "why", "cr": "100.1"}, None),
        ({}, "needs exactly one of"),
        ({"passes": True, "harness": "why"}, "needs exactly one of"),
        ({"scenario": ["nowhere"]}, "names a missing scenario 'nowhere'"),
        ({"disputed": "why"}, "needs a rule number"),
        ({"disputed": "why", "cr": "999.9"}, "needs a rule number"),
        ({"passes": True, "bug": True}, "only beside scenario or failing"),
    ],
)
def test_xmage_test_ledgers_are_checked(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    entry: dict[str, object],
    message: str | None,
) -> None:
    monkeypatch.setattr(rulings, "pinned_rules", lambda _: "100.1. A rule.\n")
    ledger = tmp_path / rulings.XMAGE_TESTS / "copy.json"
    ledger.parent.mkdir(parents=True)
    ledger.write_text(
        json.dumps({"cards/copy/A.java::a": {"hash": "0" * 12, **entry}}),
        encoding="utf-8",
    )
    card_file = tmp_path / "engine" / "cards" / "c" / "card.rs"
    card_file.parent.mkdir(parents=True)
    card_file.write_text('Scenario::new("in a card file")', encoding="utf-8")

    errors = rulings.audit_xmage(tmp_path, library_names={"in the library"})

    if message is None:
        assert errors == []
    else:
        assert len(errors) == 1 and message in errors[0], errors


def test_xmage_test_entries_must_match_the_pinned_checkout(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    checkout = tmp_path / "xmage"
    java = checkout / xmage_test_parse.TESTS / "cards" / "copy" / "A.java"
    java.parent.mkdir(parents=True)
    source = "class A extends CardTestPlayerBase { @Test public void a() {} }"
    java.write_text(source, encoding="utf-8")
    [record] = xmage_test_parse.parse(source, "cards/copy/A.java")
    ledger: Path = tmp_path / rulings.XMAGE_TESTS / "copy.json"
    ledger.parent.mkdir(parents=True)

    def audit(entries: dict[str, str]) -> list[str]:
        ledger.write_text(
            json.dumps({k: {"hash": v, "passes": True} for k, v in entries.items()}),
            encoding="utf-8",
        )
        return rulings.audit_xmage(tmp_path, library_names=set())

    right = {record["id"]: record["hash"]}
    wrong = {record["id"]: "0" * 12}
    extra = {**right, "cards/copy/A.java::gone": "0" * 12}
    # Without a checkout, and with one at another commit, only the form is checked.
    assert audit(wrong) == []
    monkeypatch.setattr(oracles, "checkout", lambda _: checkout)
    monkeypatch.setattr(oracles, "head", lambda _: "0" * 40)
    assert audit(wrong) == []
    monkeypatch.setattr(oracles, "head", lambda _: oracles.XMAGE.commit)
    assert audit(right) == []
    for entries, message in (
        ({}, "missing an entry for cards/copy/A.java::a"),
        (wrong, "stale"),
        (extra, "cards/copy/A.java::gone: no such test"),
    ):
        [error] = audit(entries)
        assert message in error
