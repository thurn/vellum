"""`card brief`: the packet a card is written from, read from a small fake store, vocabulary,
card crate, rulings file and XMage checkout, with no network and no real cache. The last test
reads the real vocabulary, so the scale lane runs this file on a vocabulary change."""

import argparse
import gzip
import hashlib
import io
import json
import shutil
import subprocess
import sys
import urllib.error
from pathlib import Path

import pytest

from vellum_tools import (
    card,
    card_store,
    citations,
    paths,
    phase_data,
    render_diff,
    oracles,
    rulings,
    scryfall,
    vocabulary,
    xmage_classes,
)

BOLT_ID = "bolt-oracle"
COUNTERSPELL_ID = "counterspell-oracle"


def record(name: str, oracle_id: str, *faces: dict[str, str]) -> card_store.Json:
    return {
        "name": name,
        "oracle_id": oracle_id,
        "scryfall_id": name,
        "first_set": "lea",
        "layout": "split" if len(faces) > 1 else "normal",
        "faces": list(faces),
    }


def write(path: Path, text: str) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="")
    return path


VOCABULARY = {
    "effect/mod.rs": """//! Effects.

/// One instruction.
#[derive(Clone, Copy)]
pub enum Effect {
    /// "Counter [spell]"
    /// ([CR 701.6a](https://yawgatog.com/resources/magic-rules/#R7016a)): "To counter a spell
    /// or ability means to cancel it."
    Counter(Objects),
    /// "[Source] deals [amount] damage to [targets]".
    Damage {
        /// How much damage is dealt.
        amount: u8,
        targets: Objects,
    },
    /// "[Player] gains [amount] life"
    GainLife { amount: u8 },
    Undocumented,
}

impl Effect {
    /// No instruction at all.
    pub const NOTHING: Effect = Effect::Sequence(&[]);

    /// Whether it does nothing: "{" and "}" in a string are not braces.
    pub const fn is_nothing(self) -> bool {
        let _ = "{";
        matches!(self, Effect::Sequence(s) if s.is_empty())
    }
}
""",
    "effect/build.rs": """//! Builders.

/// [`Effect::Counter`]: "counter [spell]".
pub const fn counter(objects: Objects) -> Effect {
    Effect::Counter(objects)
}

/// "Target spell": the first target.
pub const TARGET: Objects = target(0);

fn private_helper() {}
""",
}

CARD_FILES = {
    "cards_1993/lea/counterspell.rs": """pub static CARD: CardDef = CardDef {
    body: Behavior::Data(&counter(TARGET)),
};
pub const SCENARIOS: &[Scenario] = &[Effect::GainLife];
""",
    "cards_1993/lea/mana_leak.rs": """pub static CARD: CardDef = CardDef {
    // Effect::GainLife is only named in a comment.
    body: Behavior::Data(&unless(counter(TARGET))),
};
""",
    "cards_1993/lea/healing_salve.rs": """pub static CARD: CardDef = CardDef {
    body: Behavior::Data(&Effect::GainLife { amount: 3 }),
};
""",
}


@pytest.fixture
def sources(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> card.Sources:
    """A store of five cards, of which three are implemented, a vocabulary of a few entries."""
    cards = [
        record(
            "Counterspell",
            COUNTERSPELL_ID,
            {
                "name": "Counterspell",
                "mana_cost": "{U}{U}",
                "type_line": "Instant",
                "oracle_text": "Counter target spell.",
            },
        ),
        record(
            "Mana Leak",
            "leak-oracle",
            {
                "name": "Mana Leak",
                "mana_cost": "{1}{U}",
                "type_line": "Instant",
                "oracle_text": "Counter target spell unless its controller pays {3}.",
            },
        ),
        record(
            "Healing Salve",
            "salve-oracle",
            {
                "name": "Healing Salve",
                "mana_cost": "{W}",
                "type_line": "Instant",
                "oracle_text": "Target player gains 3 life.",
            },
        ),
        record(
            "Lightning Bolt",
            BOLT_ID,
            {
                "name": "Lightning Bolt",
                "mana_cost": "{R}",
                "type_line": "Instant",
                "oracle_text": "Lightning Bolt deals 3 damage to any target.",
            },
        ),
        record(
            "Fire // Ice",
            "fire-ice-oracle",
            {
                "name": "Fire",
                "mana_cost": "{1}{R}",
                "type_line": "Instant",
                "oracle_text": "Fire deals 2 damage divided as you choose.",
            },
            {
                "name": "Ice",
                "mana_cost": "{1}{U}",
                "type_line": "Instant",
                "oracle_text": "Tap target permanent.\nDraw a card.",
            },
        ),
    ]
    lines = [card_store.line("card", str(c["name"]), c) for c in cards]
    for face in ("Fire", "Ice"):
        alias: card_store.Json = {"alias": "Fire // Ice", "scryfall_id": "Fire // Ice"}
        lines.append(card_store.line("card", face, alias))
    store = tmp_path / "store.tsv"
    card_store.write(store, lines)
    for path, text in VOCABULARY.items():
        write(tmp_path / "vocabulary" / path, text)
    for path, text in CARD_FILES.items():
        write(tmp_path / "cards" / path, text)
    monkeypatch.setattr(phase_data, "read", lambda: "No Phase data in this fixture.")
    monkeypatch.setattr(render_diff, "rendered", lambda names: [])
    return card.Sources(
        store,
        tmp_path / "vocabulary",
        tmp_path / "cards",
        tmp_path / "card-escalations.json",
        tmp_path / "rulings-ledger.json",
    )


@pytest.fixture
def cached(own_cache: Path) -> Path:
    """A rulings file and an XMage checkout in the test's own cache; Forge's beside it."""
    rulings = [
        {
            "oracle_id": COUNTERSPELL_ID,
            "published_at": "2020-01-02",
            "comment": "Later.",
        },
        {
            "oracle_id": "other",
            "published_at": "2004-10-04",
            "comment": "Not this card.",
        },
        {
            "oracle_id": COUNTERSPELL_ID,
            "published_at": "2004-10-04",
            "comment": "Earlier.",
        },
    ]
    folder = own_cache / "scryfall"
    folder.mkdir(parents=True)
    with gzip.open(folder / "rulings.jsonl.gz", "wt") as out:
        out.writelines(json.dumps(r) + "\n" for r in rulings)
    mage = xmage_classes.checkout() / "Mage.Sets" / "src" / "mage"
    write(mage / "cards" / "c" / "Counterspell.java", "class Counterspell {}\n")
    # A class whose name is not its card's: only the set file says which it is.
    write(mage / "cards" / "l" / "BoltOfLightning.java", "class BoltOfLightning {}\n")
    write(
        mage / "sets" / "Alpha.java",
        'cards.add(new SetCardInfo("Lightning Bolt", 161, Rarity.COMMON, '
        "mage.cards.l.BoltOfLightning.class));\n",
    )
    forge = oracles.checkout(oracles.FORGE)
    write(
        forge / "res" / "cardsfolder" / "c" / "counterspell.txt", "Name:Counterspell\n"
    )
    return own_cache


def sections(text: str) -> list[str]:
    return [line[3:] for line in text.splitlines() if line.startswith("## ")]


def brief_of(name: str, sources: card.Sources) -> str:
    with card_store.Store(sources.store) as store:
        found = card.find(name, store)
    assert not isinstance(found, str), found
    return card.brief(found, sources)


def part(text: str, title: str) -> str:
    return text.split(f"## {title}\n", 1)[1].split("\n## ", 1)[0]


def test_an_unresolved_brief_includes_references(
    sources: card.Sources, cached: Path
) -> None:
    date, digest = rulings.key({"published_at": "2004-10-04", "comment": "Earlier."})
    sources.ledger.write_text(
        json.dumps(
            {
                "Counterspell": [
                    {"published_at": date, "hash": digest, "scenario": ["tested"]}
                ]
            }
        ),
        encoding="utf-8",
    )
    text = brief_of("Counterspell", sources)
    assert sections(text) == [
        "Oracle text",
        "Rulings",
        "Draft source",
        "Unresolved clauses",
        "Vocabulary",
        "XMage class",
    ]
    assert "Counterspell {U}{U}\nInstant\nCounter target spell." in part(
        text, "Oracle text"
    )
    assert (
        part(text, "Rulings").split()
        == "- 2004-10-04: Earlier. [scenario] - 2020-01-02: Later. [unrecorded]".split()
    )
    vocabulary_part = part(text, "Vocabulary")
    assert vocabulary_part.index("### Effect::Counter (") < vocabulary_part.index(
        "### build::counter ("
    )
    assert (
        "effect/mod.rs:9)" in vocabulary_part and '"Counter [spell]"' in vocabulary_part
    )
    nearest_part = part(text, "Unresolved clauses")
    leak = (sources.cards / "cards_1993" / "lea" / "mana_leak.rs").as_posix()
    # Its uses come from its definition: the comment and the scenarios name no entry.
    assert (
        f"- Mana Leak: {leak}\n    uses build::counter, build::TARGET" in nearest_part
    )
    assert "Counterspell:" not in nearest_part
    xmage_part = part(text, "XMage class")
    assert "cards/c/Counterspell.java" in xmage_part
    assert "class Counterspell {}" in xmage_part


def test_an_unimplemented_card_gets_a_brief_from_its_record(
    sources: card.Sources, cached: Path
) -> None:
    text = brief_of("Lightning Bolt", sources)
    assert "Lightning Bolt deals 3 damage to any target." in text
    assert "Scryfall has none." in part(text, "Rulings")
    assert part(text, "Vocabulary").lstrip().startswith("### Effect::Damage (")
    assert "class BoltOfLightning {}" in part(text, "XMage class")


def test_missing_rulings_and_checkout_are_said_and_the_brief_goes_on(
    sources: card.Sources, monkeypatch: pytest.MonkeyPatch
) -> None:
    def offline(url: str) -> scryfall.Json:
        raise urllib.error.URLError("offline")

    monkeypatch.setattr(scryfall, "http_get", offline)
    text = brief_of("Counterspell", sources)
    assert "not cached and could not be fetched" in part(text, "Rulings")
    assert "Mana Leak" in part(text, "Unresolved clauses")
    assert "no XMage checkout" in part(text, "XMage class")
    assert "oracle-setup" in part(text, "XMage class")


def test_an_escalated_card_brief_shows_its_missing_mechanic(
    sources: card.Sources, cached: Path
) -> None:
    sources.escalations.write_text(
        json.dumps(
            {
                "Lightning Bolt": {
                    "mechanic": "damage to any target",
                    "rule": "CR 120.3",
                    "text": "Lightning Bolt deals 3 damage to any target.",
                }
            }
        )
    )
    text = brief_of("Lightning Bolt", sources)
    assert sections(text)[:2] == ["Oracle text", "Escalation"]
    escalated = part(text, "Escalation")
    assert "Missing mechanic: damage to any target" in escalated
    assert "Rule: CR 120.3" in escalated
    # Other cards, and a missing file, show no such section.
    assert "Escalation" not in sections(brief_of("Counterspell", sources))
    sources.escalations.unlink()
    assert "Escalation" not in sections(brief_of("Lightning Bolt", sources))


def test_a_partly_written_card_brief_says_what_its_file_leaves_out(
    sources: card.Sources, cached: Path
) -> None:
    sources.escalations.write_text(
        json.dumps(
            {
                "Lightning Bolt": {
                    "mechanic": "damage to any target",
                    "rule": "CR 120.3",
                    "text": "Lightning Bolt deals 3 damage to any target.",
                    "partial": True,
                }
            }
        )
    )
    escalated = part(brief_of("Lightning Bolt", sources), "Escalation")
    assert "Partly written" in escalated
    assert "Left out: Lightning Bolt deals 3 damage" in escalated


def test_a_card_is_found_by_slug_face_or_case(sources: card.Sources) -> None:
    with card_store.Store(sources.store) as store:
        for name in ("counterspell", "COUNTERSPELL", "mana-leak", "Ice", "fire-ice"):
            found = card.find(name, store)
            assert not isinstance(found, str), name
        assert card.find("ice", store) != card.find("Counterspell", store)


def test_an_unknown_name_exits_nonzero_naming_the_closest(
    sources: card.Sources, capsys: pytest.CaptureFixture[str]
) -> None:
    code = card.run_brief(argparse.Namespace(names=["Counterspel"]), sources)
    assert code == 1
    captured = capsys.readouterr()
    assert captured.out == ""
    assert "no card named Counterspel" in captured.err
    assert "closest: Counterspell" in captured.err


def test_path_prints_a_cards_file_or_says_it_has_none(
    sources: card.Sources, capsys: pytest.CaptureFixture[str]
) -> None:
    assert card.run_path(argparse.Namespace(name="mana leak"), sources) == 0
    printed = capsys.readouterr().out.strip()
    assert printed == (sources.cards / "cards_1993/lea/mana_leak.rs").as_posix()
    assert card.run_path(argparse.Namespace(name="Fire // Ice"), sources) == 1
    captured = capsys.readouterr()
    assert captured.out == ""
    assert "Fire // Ice is a record in the card store with no file" in captured.err
    assert "cards_1993/lea/fire_ice.rs" in captured.err


READS: list[str] = []
WATCHING: list[bool] = []


def watch(event: str, args: tuple[object, ...]) -> None:
    if WATCHING and event in ("open", "os.listdir", "os.scandir") and args:
        READS.append(str(args[0]))


def test_a_brief_reads_nothing_of_forges_checkout(
    sources: card.Sources, cached: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    # K16: no brief is derived from a Forge script. An audit hook sees every file the process
    # opens and every folder it lists, however it does so; hooks cannot be removed, so this one
    # records only while the brief runs.
    sys.addaudithook(watch)
    WATCHING.append(True)
    try:
        assert card.run_brief(argparse.Namespace(names=["Counterspell"]), sources) == 0
    finally:
        WATCHING.clear()
    assert "Counterspell.java" in capsys.readouterr().out
    forge = str(oracles.checkout(oracles.FORGE).resolve())
    assert any("Counterspell.java" in r for r in READS)
    assert [r for r in READS if str(Path(r).resolve()).startswith(forge)] == []


def test_the_module_does_not_import_forge() -> None:
    loaded = subprocess.run(
        [
            sys.executable,
            "-c",
            "import sys, vellum_tools.card; print('vellum_tools.forge' in sys.modules)",
        ],
        capture_output=True,
        text=True,
        check=True,
    )
    assert loaded.stdout.strip() == "False"


def test_the_xmage_checkout_is_the_oracles() -> None:
    assert xmage_classes.checkout() == oracles.checkout(oracles.XMAGE)


def test_entries_are_documented_variants_functions_and_constants(
    tmp_path: Path,
) -> None:
    for path, text in VOCABULARY.items():
        write(tmp_path / path, text)
    found = {e.name: e for e in vocabulary.entries(tmp_path)}
    # Not the undocumented variant, a struct variant's field, the enum itself or a private
    # function.
    assert sorted(found) == [
        "Effect::Counter",
        "Effect::Damage",
        "Effect::GainLife",
        "Effect::NOTHING",
        "Effect::is_nothing",
        "build::TARGET",
        "build::counter",
    ]
    counter = found["Effect::Counter"]
    assert counter.path == tmp_path / "effect" / "mod.rs" and counter.line == 9
    assert counter.doc.startswith('"Counter [spell]"\n([CR 701.6a]')
    # What the entry says a card says, not the rule it quotes.
    assert "cancel" not in counter.words() and "counter" in counter.words()


def test_the_real_vocabulary_reads() -> None:
    found = {e.name: e for e in vocabulary.entries()}
    for name in ("Effect::Counter", "build::counter", "TargetKind::Spell"):
        entry = found[name]
        assert entry.doc
        lines = entry.path.read_text().splitlines()
        assert (
            vocabulary.VARIANT.match(lines[entry.line - 1])
            or "fn " in lines[entry.line - 1]
        )


def test_complete_brief_prints_only_oracle_draft_and_pending_render(
    sources: card.Sources, cached: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    parse: card_store.Json = {
        "oracle_text": "Lightning Bolt deals 3 damage to any target.",
        "abilities": [
            {
                "kind": "Spell",
                "description": "Lightning Bolt deals 3 damage to any target.",
                "effect": {
                    "type": "DealDamage",
                    "target": {"type": "Any"},
                    "amount": {"type": "Fixed", "value": 3},
                },
            }
        ],
    }
    monkeypatch.setattr(phase_data, "read", lambda: {"lightning bolt": parse})
    text = brief_of("Lightning Bolt", sources)
    assert sections(text) == ["Oracle text", "Draft", "Render status"]
    assert "deal_damage_to_any_target(3)" in part(text, "Draft")
    assert "Pending" in part(text, "Render status")


def citation_args(*words: str) -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    citations.register(parser.add_subparsers())
    return parser.parse_args(["citations", *words])


@pytest.fixture
def audit_root(
    sources: card.Sources,
    tmp_path: Path,
    own_cache: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> Path:
    root = tmp_path / "audit"
    (root / "data").mkdir(parents=True)
    shutil.copyfile(sources.store, root / "data/card-store.tsv")
    shutil.copytree(sources.cards, root / "engine/cards")
    write(root / rulings.JUDGE_QUESTIONS, "{}\n")
    write(root / rulings.RULES_EXAMPLES, "{}\n")
    version = citations.Version("2000-01-01", "http://127.0.0.1:9/rules.txt")
    citations.pin(root, version)
    write(
        own_cache / "rules/2000-01-01.txt",
        "601.2a Propose the spell.\n"
        "Example: Counterspell targets Lightning Bolt’s spell.\r\n"
        "  A continuation of the same paragraph.\n"
        "Example: Fire is on the stack.\n\n"
        "601.2b Make choices.\nExample: Another example.\n\n"
        "Glossary\nExample: Outside the rules.\n",
    )
    monkeypatch.setattr(paths, "REPO", root)
    write(
        root / "engine/crates/vellum_cards/src/library/cast.rs",
        'Scenario::new("cast a spell")',
    )
    return root


JUDGE_URL = "https://cranialinsertion.com/article/123"
FIRST_EXAMPLE = "Example: Counterspell targets Lightning Bolt’s spell.\r\n  A continuation of the same paragraph."


def test_rules_examples_list_unrecorded_paragraphs_and_only_draft_printed_entries(
    audit_root: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    args = citation_args("examples", "1")
    assert args.func(args) == 0
    shown = capsys.readouterr().out
    digest = hashlib.sha256(FIRST_EXAMPLE.encode()).hexdigest()[:12]
    assert shown.splitlines()[0] == f"601.2a {digest}"
    assert FIRST_EXAMPLE in shown
    assert "Counterspell (has a card file), Lightning Bolt (no card file)" in shown
    path = audit_root / rulings.RULES_EXAMPLES
    assert json.loads(path.read_text()) == {}

    args = citation_args("examples", "1", "--add")
    assert args.func(args) == 0
    assert capsys.readouterr().out == shown
    assert json.loads(path.read_text()) == {
        "601.2a": [
            {
                "hash": digest,
                "cards": ["Counterspell", "Lightning Bolt"],
                "untestable": "",
            }
        ]
    }
    assert any(
        "needs an untestable reason" in error
        for error in rulings.audit_sources(audit_root)
    )
    args = citation_args("examples")
    assert args.func(args) == 0
    remaining = capsys.readouterr().out
    assert "Fire // Ice (no card file)" in remaining
    assert "601.2b" in remaining
    assert "Outside the rules" not in remaining
    assert FIRST_EXAMPLE not in remaining


def test_judge_question_hashes_trimmed_utf8_and_drafts_once(
    audit_root: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    question = "What happens after it’s cast?\nCan I respond?"
    digest = hashlib.sha256(question.encode()).hexdigest()[:12]
    path = audit_root / rulings.JUDGE_QUESTIONS
    for add in ([], ["--add"], ["--add"]):
        monkeypatch.setattr(sys, "stdin", io.StringIO(f"  {question}\n"))
        args = citation_args("question", JUDGE_URL, *add)
        assert args.func(args) == 0
        assert capsys.readouterr().out == digest + "\n"
        expected = (
            {JUDGE_URL: [{"hash": digest, "cards": [], "untestable": ""}]}
            if add
            else {}
        )
        assert json.loads(path.read_text()) == expected
    assert question not in path.read_text()


def test_rulesguru_filters_missing_cards_skips_known_ids_and_drafts_entries(
    audit_root: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    from vellum_tools import rulesguru

    q_keep = "Counterspell targets Lightning Bolt. What happens?"
    digest_keep = hashlib.sha256(q_keep.encode()).hexdigest()[:12]
    url_keep = "https://rulesguru.org/?10RGBseed"
    url_known = "https://rulesguru.org/?12RGBoldseed"
    write(
        audit_root / rulings.JUDGE_QUESTIONS,
        json.dumps(
            {
                url_known: [
                    {
                        "hash": "a" * 12,
                        "cards": ["Counterspell"],
                        "cr": "601.2a",
                        "covered": "cast a spell",
                    }
                ]
            }
        ),
    )
    batches = [
        [
            {
                "id": 10,
                "level": "3",
                "complexity": "Intermediate",
                "url": url_keep,
                "questionSimple": q_keep,
                "answerSimpleCited": "Counterspell counters it. (601.2a)",
                "citedRules": {"601.2a": {"ruleNumber": "601.2a"}},
                "includedCards": [
                    {"name": "Counterspell"},
                    {"name": "Lightning Bolt"},
                ],
            },
            {
                "id": 12,
                "level": "2",
                "complexity": "Simple",
                "url": "https://rulesguru.org/?12RGBnewseed",
                "questionSimple": "Already recorded with another template seed.",
                "answerSimple": "Skipped.",
                "citedRules": {},
                "includedCards": [{"name": "Counterspell"}],
            },
            {
                "id": 14,
                "level": "2",
                "complexity": "Simple",
                "url": "https://rulesguru.org/?14RGBtooManyMissing",
                "questionSimple": "Needs two missing cards.",
                "answerSimple": "Filtered out.",
                "citedRules": {},
                "includedCards": [
                    {"name": "Lightning Bolt"},
                    {"name": "Fire"},
                ],
            },
            {
                "id": 16,
                "level": "3",
                "complexity": "Simple",
                "url": "https://rulesguru.org/?16RGBunlistedCard",
                "questionSimple": "Mentions a card outside the store.",
                "answerSimple": "Skipped.",
                "citedRules": {},
                "includedCards": [{"name": "Not In Store"}],
            },
        ],
        [],
    ]
    monkeypatch.setattr(
        rulesguru,
        "fetch_batch",
        lambda previous_id, levels, **kwargs: batches.pop(0) if batches else [],
    )

    args = citation_args("rulesguru", "5", "--after", "1", "--max-missing", "1")
    assert args.func(args) == 0
    shown = capsys.readouterr().out
    assert f"#10 (L3, Intermediate) {digest_keep} {url_keep}" in shown
    assert "Counterspell (has a card file), Lightning Bolt (no card file)" in shown
    assert "Rules: 601.2a" in shown
    assert "#12" not in shown
    assert "#14" not in shown
    assert "#16" not in shown
    assert "Last ID: 16" in shown
    assert url_keep not in json.loads(
        (audit_root / rulings.JUDGE_QUESTIONS).read_text()
    )

    batches.extend(
        [
            [
                {
                    "id": 10,
                    "level": "3",
                    "complexity": "Intermediate",
                    "url": url_keep,
                    "questionSimple": q_keep,
                    "answerSimpleCited": "Counterspell counters it. (601.2a)",
                    "citedRules": {"601.2a": {"ruleNumber": "601.2a"}},
                    "includedCards": [
                        {"name": "Counterspell"},
                        {"name": "Lightning Bolt"},
                    ],
                }
            ],
            [],
        ]
    )
    args = citation_args(
        "rulesguru", "5", "--after", "1", "--max-missing", "1", "--add"
    )
    assert args.func(args) == 0
    capsys.readouterr()
    ledger = json.loads((audit_root / rulings.JUDGE_QUESTIONS).read_text())
    assert ledger[url_keep] == [
        {
            "hash": digest_keep,
            "cards": ["Counterspell", "Lightning Bolt"],
            "untestable": "",
        }
    ]
    assert q_keep not in (audit_root / rulings.JUDGE_QUESTIONS).read_text()
    assert rulings.question_url("https://rulesguru.net/?3518")
    assert not rulings.question_url("https://rulesguru.org.example/?3518")


@pytest.mark.parametrize(
    ("source", "key", "entries", "message"),
    [
        (
            rulings.JUDGE_QUESTIONS,
            "https://cranialinsertion.com.example/article",
            [],
            "approved judge question host",
        ),
        (rulings.JUDGE_QUESTIONS, JUDGE_URL, [], "nonempty list of entries"),
        (rulings.JUDGE_QUESTIONS, JUDGE_URL, [1], "must be an object"),
        (rulings.JUDGE_QUESTIONS, JUDGE_URL, [{"hash": "ABC"}], "lowercase hex hash"),
        (
            rulings.JUDGE_QUESTIONS,
            JUDGE_URL,
            [{"hash": "1" * 12, "cards": []}],
            "exactly one",
        ),
        (
            rulings.JUDGE_QUESTIONS,
            JUDGE_URL,
            [{"hash": "1" * 12, "failing": "A failure.", "scenario": []}],
            "exactly one",
        ),
        (
            rulings.JUDGE_QUESTIONS,
            JUDGE_URL,
            [{"hash": "1" * 12, "unconfirmed": "Unsure."}] * 2,
            "listed twice",
        ),
        (
            rulings.JUDGE_QUESTIONS,
            JUDGE_URL,
            [{"hash": "1" * 12, "unconfirmed": "Unsure."}],
            "needs a cards list",
        ),
        (
            rulings.JUDGE_QUESTIONS,
            JUDGE_URL,
            [{"hash": "1" * 12, "cards": ["Fire"], "unconfirmed": "Unsure."}],
            "not a full card name",
        ),
        (
            rulings.JUDGE_QUESTIONS,
            JUDGE_URL,
            [{"hash": "1" * 12, "cards": [], "scenario": ["cast a spell"]}],
            "pinned release in cr",
        ),
        (
            rulings.JUDGE_QUESTIONS,
            JUDGE_URL,
            [{"hash": "1" * 12, "cards": [], "cr": "999.2a", "unconfirmed": "Unsure."}],
            "pinned release in cr",
        ),
        (
            rulings.JUDGE_QUESTIONS,
            JUDGE_URL,
            [{"hash": "1" * 12, "cards": [], "cr": "601.2a", "scenario": ["missing"]}],
            "missing scenario",
        ),
        (rulings.RULES_EXAMPLES, "999.2", [], "unknown rule"),
        (
            rulings.RULES_EXAMPLES,
            "601.2b",
            [
                {
                    "hash": rulings.digest(FIRST_EXAMPLE),
                    "cards": [],
                    "covered": "cast a spell",
                }
            ],
            "hash matches no example",
        ),
    ],
    ids=[
        "judge-host",
        "empty-page",
        "entry-object",
        "hash-format",
        "missing-disposition",
        "multiple-dispositions",
        "repeated-hash",
        "cards-required",
        "full-card-name",
        "rule-required",
        "unknown-judge-rule",
        "missing-scenario",
        "unknown-example-rule",
        "wrong-example-hash",
    ],
)
def test_audit_ledgers_reject_invalid_entries(
    audit_root: Path, source: str, key: str, entries: object, message: str
) -> None:
    write(audit_root / source, json.dumps({key: entries}))
    (error,) = rulings.audit_sources(audit_root)
    assert source in error and message in error


def test_audit_sources_accept_evidence_and_detect_reworded_examples(
    audit_root: Path,
    own_cache: Path,
) -> None:
    write(
        audit_root / rulings.JUDGE_QUESTIONS,
        json.dumps(
            {
                JUDGE_URL: [
                    {"hash": "1" * 12, "cards": [], "unconfirmed": "Sources disagree."},
                    {
                        "hash": "2" * 12,
                        "cards": [],
                        "cr": "601.2a",
                        "scenario": ["cast a spell"],
                    },
                    {
                        "hash": "3" * 12,
                        "cards": [],
                        "cr": "601.2a",
                        "waiting": ["Lightning Bolt"],
                    },
                ],
            }
        ),
    )
    write(
        audit_root / rulings.RULES_EXAMPLES,
        json.dumps(
            {
                "601.2a": [
                    {
                        "hash": rulings.digest(FIRST_EXAMPLE),
                        "cards": [],
                        "failing": "Vellum allows a target the rules prohibit.",
                    },
                ],
            }
        ),
    )
    assert rulings.audit_sources(audit_root) == []
    release = own_cache / "rules/2000-01-01.txt"
    release.write_text(
        release.read_text(encoding="utf-8", newline="").replace(
            "same paragraph", "example"
        ),
        encoding="utf-8",
    )
    (error,) = rulings.audit_sources(audit_root)
    assert "hash matches no example" in error
