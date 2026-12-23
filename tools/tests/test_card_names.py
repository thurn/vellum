import json
from pathlib import Path

from vellum_tools import card_files, card_names, card_store, paths, set_groups

NAMES = ["Ponder", "Jace, the Mind Sculptor", "Jace", "Aang's Iceberg", "Island"]
INDEX = card_names.NameIndex(
    [n for n in NAMES if n not in card_names.BASIC_LAND_TYPES], {"PONDER"}
)
ENGINE = "engine/crates/vellum_rules/src"


def write(root: Path, rel: str, text: str) -> None:
    (root / rel).parent.mkdir(parents=True, exist_ok=True)
    (root / rel).write_text(text)


def test_names_are_found_whole_and_longest_first() -> None:
    assert INDEX.in_line('x = "Ponder";') == ["Ponder"]
    assert INDEX.in_line("Pondering, Jace, the Mind Sculptor's +2") == [
        "Jace, the Mind Sculptor"
    ]
    assert INDEX.in_line("Aang's Iceberg and Jace") == ["Aang's Iceberg", "Jace"]
    assert INDEX.in_line("names::PONDER, names::OTHER, decks::TEST_DECKS") == [
        "names::PONDER",
        "decks::TEST_DECKS",
    ]
    assert INDEX.in_line("Subtype::Island") == []


def test_a_card_in_code_counts_but_not_in_a_comment_a_doc_or_a_test(
    tmp_path: Path,
) -> None:
    write(
        tmp_path,
        f"{ENGINE}/a.rs",
        '// Ponder here\n/// Ponder too\nconst A: &str = "Ponder";\n'
        '/* Jace\n */ fn f() -> &\'static str { r#"Jace"# }\n'
        '#[cfg(test)]\nmod tests {\n    const T: &str = "Ponder";\n}\n'
        'const B: &str = "Ponder";\n',
    )
    write(tmp_path, f"{ENGINE}/tests/b.rs", 'const T: &str = "Ponder";\n')
    write(tmp_path, f"{ENGINE}/c_tests.rs", 'const T: &str = "Ponder";\n')
    write(tmp_path, f"{ENGINE}/expert/d.rs", 'const T: &str = "Ponder";\n')
    write(
        tmp_path,
        "tools/src/vellum_tools/f.py",
        '"""Ponder."""\n# Ponder\nX = "Ponder"\n',
    )
    write(
        tmp_path, "engine/crates/vellum_cards/src/g.rs", 'const T: &str = "Ponder";\n'
    )
    hits = card_names.scan(tmp_path, INDEX)
    assert {path: [n for _, n in found] for path, found in hits.items()} == {
        f"{ENGINE}/a.rs": ["Ponder", "Jace", "Ponder"],
        "tools/src/vellum_tools/f.py": ["Ponder"],
    }
    assert hits[f"{ENGINE}/a.rs"][0][0] == 3


def test_the_allowlist_may_only_shrink() -> None:
    hits = {"a.rs": [(1, "Ponder")] * 2, "b.rs": [(1, "Jace")]}
    assert card_names.problems(hits, {"a.rs": 2, "b.rs": 1}, [], []) == []
    rose = card_names.problems(hits, {"a.rs": 1, "b.rs": 1}, [], [])
    assert len(rose) == 1 and "a.rs: 2 card names, up from 1" in rose[0]
    new = card_names.problems(hits, {"a.rs": 2}, [], [])
    assert len(new) == 1 and "b.rs" in new[0] and "not on the allowlist" in new[0]
    stale = card_names.problems(hits, {"a.rs": 3, "b.rs": 1, "c.rs": 1}, [], [])
    assert len(stale) == 2
    assert "lower it to 2" in stale[0]
    assert "c.rs: 0 card names" in stale[1] and "remove the entry" in stale[1]


def test_a_listed_mechanic_that_is_gone_fails() -> None:
    sources = [
        card_names.lex_c_like(
            "pub enum Rule { OneCard, Other }\n"
            "pub struct Player<L> { pub flag: bool }\n"
            "impl<L: Layout> Player<L> { fn helper(&self) {} }\n"
            "// enum Rule { Gone }\n",
            rust=True,
        )[1]
    ]
    listed = [
        "Rule::OneCard",
        "Rule::Gone",
        "Player::flag",
        "Player::helper",
        "Face::x",
    ]
    assert card_names.missing_mechanics(listed, sources) == ["Rule::Gone", "Face::x"]
    found = card_names.problems({}, {}, listed, sources)
    assert [line.split(":")[0] for line in found] == ["Rule", "Face"]


def test_the_check_over_a_tree(tmp_path: Path) -> None:
    write(tmp_path, f"{ENGINE}/rules.rs", "pub enum Rule { OneCard }\n")
    write(tmp_path, f"{ENGINE}/names.rs", 'const A: &str = "Ponder";\n')
    allowlist = tmp_path / "allowlist.json"
    allowlist.write_text(
        json.dumps({"names": {f"{ENGINE}/names.rs": 1}, "mechanics": ["Rule::OneCard"]})
    )
    assert card_names.check(tmp_path, allowlist, INDEX) == []
    # A card named in another engine file fails.
    write(tmp_path, f"{ENGINE}/cast.rs", 'fn f() { cast("Ponder"); }\n')
    [added] = card_names.check(tmp_path, allowlist, INDEX)
    assert "cast.rs" in added and "not on the allowlist" in added
    (tmp_path / ENGINE / "cast.rs").unlink()
    # A name removed leaves the allowlisted count stale, and the mechanic's removal likewise.
    write(tmp_path, f"{ENGINE}/names.rs", "")
    write(tmp_path, f"{ENGINE}/rules.rs", "pub enum Rule {}\n")
    stale = card_names.check(tmp_path, allowlist, INDEX)
    assert (
        len(stale) == 2
        and "remove the entry" in stale[0]
        and "Rule::OneCard" in stale[1]
    )
    # Shrinking rewrites the file to match, and never raises a count.
    assert card_names.check(tmp_path, allowlist, INDEX, shrink=True) == []
    assert json.loads(allowlist.read_text()) == {"names": {}, "mechanics": []}
    write(tmp_path, f"{ENGINE}/names.rs", 'const A: &str = "Ponder";\n')
    assert len(card_names.check(tmp_path, allowlist, INDEX, shrink=True)) == 1


def test_a_card_file_names_its_card_by_its_path(tmp_path: Path) -> None:
    lea, wwk = "engine/cards/cards_1993/lea", "engine/cards/cards_2010/wwk"
    for path in (
        f"{lea}/counterspell.rs",
        f"{wwk}/jace_the_mind_sculptor.rs",
        # A file in a set its card was not first printed in, and a crate's own files.
        f"{wwk}/counterspell.rs",
        "engine/cards/cards_1993/lib.rs",
        "engine/crates/vellum_rules/src/blue/counterspell.rs",
    ):
        write(tmp_path, path, "")
    changed = [
        f"{wwk}/jace_the_mind_sculptor.rs",
        f"{lea}/counterspell.rs",
        f"{wwk}/counterspell.rs",
        "engine/cards/cards_1993/lib.rs",
        f"{lea}/deleted.rs",
        "engine/crates/vellum_rules/src/blue/counterspell.rs",
        f"{lea}/counterspell.rs",
    ]
    assert card_files.cards_in(changed, tmp_path) == [
        "Jace, the Mind Sculptor",
        "Counterspell",
    ]


def test_every_card_file_is_where_its_first_printing_puts_it() -> None:
    files = card_files.files()
    assert len(files) >= 47
    groups = set_groups.SetGroups()
    with card_store.Store() as store:
        for path in files:
            name = card_files.name_of(path, store)
            assert name is not None, f"{path} is no card of its set in the store"
            record = store.card(name)
            assert record is not None and groups.card_path(record) == path
    rels = [p.relative_to(paths.REPO).as_posix() for p in files]
    assert len(card_files.cards_in(rels)) == len(files)


def test_names_has_a_constant_for_every_deck_card_and_card_file() -> None:
    constants = card_files.constants()
    assert constants["JACE_VRYNS_PRODIGY"] == "Jace, Vryn's Prodigy"
    assert constants["FOREST"] == "Forest"
    assert set(card_files.implemented()) <= set(constants.values())


def test_generic_vocabulary_passes_while_card_references_fail_side_by_side(
    tmp_path: Path,
) -> None:
    wave_index = card_names.NameIndex(
        [
            "Afflict",
            "Catalog",
            "Enrage",
            "Fabricate",
            "Harmonize",
            "Jump",
            "Lifelink",
            "Pain",
            "Pain // Suffering",
            "Phyresis",
            "Ponder",
            "Probe",
            "Regenerate",
        ],
        {"PAIN", "PONDER", "PROBE", "REGENERATE"},
    )
    # Benign generic vocabulary uses in Rust pass.
    write(
        tmp_path,
        f"{ENGINE}/vocab_ok.rs",
        "use catalog::Catalog;\n"
        "pub enum Effect { Regenerate(Objects) }\n"
        "pub enum Designation { Enrage }\n"
        "pub struct Catalog { pub n: usize }\n"
        "fn handle(e: Effect, d: Designation) -> Option<Catalog> {\n"
        '    let _ = match e { Effect::Regenerate(_) => format!("Afflict {n}") };\n'
        '    let _ = match d { Designation::Enrage => format!("Enrage — {text}") };\n'
        '    let _ = "Jump-start";\n'
        "    Some(Catalog { n: 0 })\n"
        "}\n",
    )
    # Benign uses alongside genuine violations in the same Rust file: only violations report.
    write(
        tmp_path,
        f"{ENGINE}/vocab_mixed.rs",
        "fn check(e: Effect, d: Designation) {\n"
        "    let _ = Effect::Regenerate(x);\n"
        "    let _ = match d {\n"
        '        Designation::Enrage => format!("Enrage — {text}"),\n'
        '        Designation::Other => format!("Pain"),\n'
        "    };\n"
        "    enum SpecialCard { Regenerate }\n"
        "    let _ = SpecialCard::Regenerate;\n"
        '    let _ = "Regenerate";\n'
        '    let _ = "Pain // Suffering";\n'
        "    let _ = names::PROBE;\n"
        "}\n",
    )
    # Benign generic vocabulary uses in Python pass.
    write(
        tmp_path,
        "tools/src/vellum_tools/vocab_ok.py",
        'CORE_FIELDS = """\nprobe: Option<game_probe::explain::Probe>\n"""\n'
        '_SHARED_WORD_COUNTERS = tuple("Pain Phyresis".split())\n'
        'KEYWORD_COUNTERS = {"Lifelink": ("Lifelink", "LIFELINK")}\n'
        'OBJECT_EFFECTS = {"Regenerate": "regenerate"}\n'
        'def harmonize(v):\n    return f"Harmonize {v}"\n'
        'KEYWORDS.register("Harmonize", harmonize)\n'
        'def check_kw(keyword):\n    return keyword in ("Foretell", "Harmonize")\n'
        'HYPHEN = "Jump-start"\n',
    )
    # Benign uses alongside genuine violations in the same Python file: only violations report.
    write(
        tmp_path,
        "tools/src/vellum_tools/vocab_mixed.py",
        '_SHARED_WORD_COUNTERS = ("Pain", "Phyresis")\n'
        'CORE_FIELDS = """\nprobe: Option<game_probe::explain::Probe>\n"""\n'
        'def harmonize():\n    a = "Harmonize"\n    b = "Ponder"\n    return a, b\n'
        'KEYWORDS.register("Harmonize", harmonize)\n'
        'CARD = "Probe"\n'
        "def branch(card):\n"
        '    if card == "Pain":\n'
        "        return True\n"
        '    if card in ("Phyresis", "Pain // Suffering"):\n'
        "        return True\n"
        '    return card == "Jump"\n',
    )
    # TypeScript: comments and hyphenated compounds pass; card strings fail.
    write(
        tmp_path,
        "tools/src/vellum_tools/card_ref.ts",
        "// Probe in comment\n"
        'const ok = "Jump-start";\n'
        'const bad1 = "Pain";\n'
        'const bad2 = "Pain // Suffering";\n',
    )
    hits = card_names.scan(tmp_path, wave_index)
    assert f"{ENGINE}/vocab_ok.rs" not in hits
    assert "tools/src/vellum_tools/vocab_ok.py" not in hits
    assert hits[f"{ENGINE}/vocab_mixed.rs"] == [
        (5, "Pain"),
        (7, "Regenerate"),
        (8, "Regenerate"),
        (9, "Regenerate"),
        (10, "Pain // Suffering"),
        (11, "names::PROBE"),
    ]
    assert hits["tools/src/vellum_tools/vocab_mixed.py"] == [
        (7, "Ponder"),
        (10, "Probe"),
        (12, "Pain"),
        (14, "Phyresis"),
        (14, "Pain // Suffering"),
        (16, "Jump"),
    ]
    assert hits["tools/src/vellum_tools/card_ref.ts"] == [
        (3, "Pain"),
        (4, "Pain // Suffering"),
    ]


def test_protocol_and_effect_types_do_not_hide_card_references(tmp_path: Path) -> None:
    index = card_names.NameIndex(
        ["Status // Statue", "Status", "Statue", "Regeneration", "Lifelink"],
        {"STATUS_STATUE", "REGENERATION"},
    )
    rust = f"{ENGINE}/types.rs"
    write(
        tmp_path,
        rust,
        """use crate::protocol::Status;
pub use protocol::{Status, StopsSetting};
use super::{
    PlayerView, Status, TargetRef,
};
use vellum_card::{Prompt, Regeneration};
pub enum Regeneration { Allowed, Forbidden }
pub enum Continuous<L> { Regeneration(Permanent<L>), Statue }
pub enum Payload<L> { Other(L), Regeneration }
fn view(status: Option<&Status>, regeneration: Regeneration) -> Status {
    let _ = crate::protocol::Status::Playing;
    let _ = Regeneration::Forbidden;
    let _ = Continuous::Regeneration(permanent);
    let _ = match payload { Payload::Regeneration => "Regeneration", _ => "Status" };
    Status::Idle
}
use cards::{Status, Regeneration};
enum SpecialCard { Status, Regeneration }
let _ = (SpecialCard::Status, SpecialCard::Regeneration);
let _ = (Status, Regeneration);
let _ = (names::STATUS_STATUE, names::REGENERATION);
let _ = ("Status // Statue", "Statue");
enum Capability { Lifelink, Regeneration }
let _ = (Capability::Lifelink, SpecialCard::Lifelink);
fn display(s: crate::protocol::Status) -> vellum_card::Regeneration { todo!() }
""",
    )
    python = "tools/src/vellum_tools/host.py"
    write(
        tmp_path,
        python,
        'cmd = ["limactl", "list", "--format", "{{.Name}} {{.Status}}"]\n'
        'cmd = ["limactl", "list", "--format", "{{.Status}} Status"]\n'
        'card = "{{.Status}}"\n'
        'card = "Regeneration"\n',
    )
    assert card_names.scan(tmp_path, index) == {
        rust: [
            (8, "Statue"),
            (14, "Regeneration"),
            (14, "Status"),
            (17, "Status"),
            (17, "Regeneration"),
            (18, "Status"),
            (18, "Regeneration"),
            (19, "Status"),
            (19, "Regeneration"),
            (20, "Status"),
            (20, "Regeneration"),
            (21, "names::STATUS_STATUE"),
            (21, "names::REGENERATION"),
            (22, "Status // Statue"),
            (22, "Statue"),
            (22, "Statue"),
            (23, "Regeneration"),
            (24, "Lifelink"),
        ],
        python: [(2, "Status"), (3, "Status"), (4, "Regeneration")],
    }


def test_replicate_vocabulary_preserves_split_card_references(tmp_path: Path) -> None:
    index = card_names.NameIndex(
        ["Repudiate // Replicate", "Repudiate", "Replicate"],
        {"REPUDIATE_REPLICATE"},
    )
    write(
        tmp_path,
        f"{ENGINE}/replicate_vocabulary.rs",
        """enum CastingOption { Replicate(ManaCost) }
enum CastingKind { Replicate }
enum CastingName { Replicate }
enum OptionKind { Replicate }
enum PaidCost { Replicate }
enum CastStep<L> { Replicate { most: L::Count } }
enum Capability { Replicate }
purposes! { Replicate = "replicate" => Number, }
fn handle(option: CastingOption, step: CastStep<L>) {
    let _ = match option { CastingOption::Replicate(_) => CastingName::Replicate };
    let _ = (CastingKind::Replicate, OptionKind::Replicate, PaidCost::Replicate);
    let _ = matches!(step, CastStep::Replicate { .. });
    let _ = (Capability::Replicate, Purpose::Replicate);
    let _ = format!("Replicate {cost}");
}
""",
    )
    references = f"{ENGINE}/replicate_references.rs"
    write(
        tmp_path,
        references,
        """enum CastingOption { Repudiate }
enum SpecialCard { Replicate }
let _ = (CastingOption::Repudiate, SpecialCard::Replicate);
let _ = Replicate;
let _ = match option { CastingOption::Replicate(_) => "Replicate" };
let _ = match name { CastingName::Replicate => SpecialCard::Replicate };
let _ = match purpose { Purpose::Replicate => "Repudiate // Replicate" };
let _ = names::REPUDIATE_REPLICATE;
""",
    )

    assert card_names.scan(tmp_path, index) == {
        references: [
            (1, "Repudiate"),
            (2, "Replicate"),
            (3, "Repudiate"),
            (3, "Replicate"),
            (4, "Replicate"),
            (5, "Replicate"),
            (6, "Replicate"),
            (7, "Repudiate // Replicate"),
            (7, "Replicate"),
            (8, "names::REPUDIATE_REPLICATE"),
        ]
    }


def test_a_keyword_that_names_a_card_passes_as_rules_text(tmp_path: Path) -> None:
    index = card_names.NameIndex(["Vanishing"], set())
    source = """let _ = CounterKeyword::Vanishing;
let _ = "Vanishing";
let _ = "Vanishing (At the beginning of your upkeep.)";
"""
    for directory in ("vellum_card/src/render", "vellum_rules/src"):
        path = tmp_path / "engine" / "crates" / directory / "counters.rs"
        path.parent.mkdir(parents=True)
        path.write_text(source)
    hits = card_names.scan(tmp_path, index)
    assert hits == {
        "engine/crates/vellum_rules/src/counters.rs": [
            (2, "Vanishing"),
            (3, "Vanishing"),
        ]
    }
