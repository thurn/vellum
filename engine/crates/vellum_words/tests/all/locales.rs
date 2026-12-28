//! The six locales' rules, each from a small Fluent file in `tests/words/<locale>`: plural forms,
//! a number, a list and a nested message, and how each sorts accented card names.

use std::path::Path;

use vellum_messages::{Arg, ArgName, ModuleMessage, Msg};
use vellum_words::{ModuleWords, Words};

fn words(locale: &str) -> Words {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/words")
        .join(locale);
    Words::load_folder(locale, &folder).unwrap_or_else(|error| panic!("{locale}: {error}"))
}

/// What a locale's test file and rules give.
struct Expected {
    locale: &'static str,
    /// `prompt-discard-cards` with 0, 1 and 2.
    discards: [&'static str; 3],
    /// `hud-notices-game` with 1234567 written by `NUMBER`.
    number: &'static str,
    /// `log-plays-first` with the three names `Ana`, `Ben` and `Cy`, written by `LIST`.
    list: &'static str,
    /// `error-cause` with the nested message `hud-library`.
    nested: &'static str,
    /// `SORT_INPUT` sorted.
    sorted: [&'static str; 8],
}

/// Card names whose order differs between the locales.
const SORT_INPUT: [&str; 8] = [
    "Zombie", "Ñu", "Nube", "Élan", "Elfe", "Ärger", "Affe", "Ofen",
];

const EXPECTED: [Expected; 6] = [
    Expected {
        locale: "en-US",
        discards: ["Discard 0 cards.", "Discard a card.", "Discard 2 cards."],
        number: "Game 1,234,567",
        list: "Ana, Ben and Cy play first",
        nested: "Could not save: Library",
        sorted: [
            "Affe", "Ärger", "Élan", "Elfe", "Ñu", "Nube", "Ofen", "Zombie",
        ],
    },
    Expected {
        locale: "ja",
        discards: [
            "カードを0枚捨てる。",
            "カードを1枚捨てる。",
            "カードを2枚捨てる。",
        ],
        number: "第1,234,567ゲーム",
        list: "Ana、Ben、Cyが先攻",
        nested: "保存できませんでした：ライブラリー",
        sorted: [
            "Affe", "Ärger", "Élan", "Elfe", "Ñu", "Nube", "Ofen", "Zombie",
        ],
    },
    Expected {
        locale: "fr",
        // French uses the singular for zero.
        discards: [
            "Défaussez 0 carte.",
            "Défaussez 1 carte.",
            "Défaussez 2 cartes.",
        ],
        number: "Partie 1\u{202f}234\u{202f}567",
        list: "Ana, Ben et Cy commencent",
        nested: "Impossible d’enregistrer : Bibliothèque",
        sorted: [
            "Affe", "Ärger", "Élan", "Elfe", "Ñu", "Nube", "Ofen", "Zombie",
        ],
    },
    Expected {
        locale: "it",
        discards: ["Scarta 0 carte.", "Scarta una carta.", "Scarta 2 carte."],
        number: "Partita 1.234.567",
        list: "Ana, Ben e Cy iniziano",
        nested: "Impossibile salvare: Grimorio",
        sorted: [
            "Affe", "Ärger", "Élan", "Elfe", "Ñu", "Nube", "Ofen", "Zombie",
        ],
    },
    Expected {
        locale: "de",
        discards: [
            "Wirf 0 Karten ab.",
            "Wirf eine Karte ab.",
            "Wirf 2 Karten ab.",
        ],
        number: "Spiel 1.234.567",
        list: "Ana, Ben und Cy beginnen",
        nested: "Speichern fehlgeschlagen: Bibliothek",
        sorted: [
            "Affe", "Ärger", "Élan", "Elfe", "Ñu", "Nube", "Ofen", "Zombie",
        ],
    },
    Expected {
        locale: "es",
        discards: [
            "Descarta 0 cartas.",
            "Descarta una carta.",
            "Descarta 2 cartas.",
        ],
        number: "Partida 1.234.567",
        list: "Empiezan Ana, Ben y Cy",
        nested: "No se pudo guardar: Biblioteca",
        // Spanish sorts `ñ` as its own letter after `n`.
        sorted: [
            "Affe", "Ärger", "Élan", "Elfe", "Nube", "Ñu", "Ofen", "Zombie",
        ],
    },
];

#[test]
fn each_locale_formats_by_its_own_rules() {
    for expected in &EXPECTED {
        let words = words(expected.locale);
        let locale = expected.locale;
        for (count, text) in (0..).zip(expected.discards) {
            assert_eq!(
                words.format(&Msg::prompt_discard_cards(count)),
                text,
                "{locale}: plural of {count}"
            );
        }
        assert_eq!(
            words.format(&Msg::hud_notices_game(1_234_567)),
            expected.number,
            "{locale}: number"
        );
        let list = words.format_with(
            &Msg::log_plays_first("Ana"),
            &[
                (ArgName::Cause, Arg::Text("Ben".into())),
                (ArgName::Most, Arg::Text("Cy".into())),
            ],
        );
        assert_eq!(list, expected.list, "{locale}: list");
        assert_eq!(
            words.format(&Msg::error_cause(Msg::hud_library())),
            expected.nested,
            "{locale}: nested message"
        );
        let mut names = SORT_INPUT;
        names.sort_by(|a, b| words.compare(a, b));
        assert_eq!(names, expected.sorted, "{locale}: sorting");
    }
}

#[test]
fn a_message_missing_in_japanese_falls_back_to_english() {
    let words = words("ja");
    assert_eq!(words.format(&Msg::prompt_pass()), "Pass");
    // A message in neither test file comes from the compiled-in English files.
    assert_eq!(words.format(&Msg::hud_graveyard()), "Graveyard");
}

#[test]
fn locale_operations_follow_the_locale() {
    let german = Words::new("de").expect("a locale");
    assert_eq!(german.upper("Straße"), "STRASSE");
    assert_eq!(german.signed(-1234), "-1.234");
    assert_eq!(german.possessive("Gegner", '\''), "Gegner");
    let turkish_free = Words::new("fr").expect("a locale");
    assert_eq!(turkish_free.lower("ÉLAN"), "élan");
    assert!(Words::new("not a locale!").is_err());
}

#[test]
fn module_messages_load_only_the_bundles_they_use() {
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    static FRENCH: AtomicUsize = AtomicUsize::new(0);
    static ENGLISH: AtomicUsize = AtomicUsize::new(0);
    static SECOND: AtomicUsize = AtomicUsize::new(0);

    let first = ModuleWords {
        module: "first",
        files: |locale| match locale {
            "fr" => {
                FRENCH.fetch_add(1, Relaxed);
                &[("menu.ftl", "prompt-pass = Premier\n")]
            }
            "en-US" => {
                ENGLISH.fetch_add(1, Relaxed);
                &[(
                    "menu.ftl",
                    "prompt-pass = First\n    .tip = { $local-key } { NUMBER($total) }\n",
                )]
            }
            _ => panic!("unexpected locale {locale}"),
        },
    };
    let second = ModuleWords {
        module: "second",
        files: |locale| {
            SECOND.fetch_add(1, Relaxed);
            match locale {
                "fr" => &[],
                "en-US" => &[("menu.ftl", "prompt-pass = Second\n")],
                _ => panic!("unexpected locale {locale}"),
            }
        },
    };
    let pass = |module| {
        Msg::from(ModuleMessage {
            module,
            id: "prompt-pass",
            args: vec![],
        })
    };
    let core = words("fr");
    let nested = Msg::error_cause(pass("first"));
    assert_eq!(
        core.format(&nested),
        "Impossible d’enregistrer : first:prompt-pass"
    );
    let registered = core.with_modules(&[first, second]);
    assert_eq!(registered.format(&Msg::prompt_pass()), "Passer");
    assert_eq!(FRENCH.load(Relaxed), 0);
    assert_eq!(ENGLISH.load(Relaxed), 0);
    assert_eq!(SECOND.load(Relaxed), 0);

    assert_eq!(
        registered.format(&nested),
        "Impossible d’enregistrer : Premier"
    );
    assert_eq!(FRENCH.load(Relaxed), 1);
    assert_eq!(ENGLISH.load(Relaxed), 0);

    // A missing attribute falls back to this module's English number rules. The
    // nested core message still uses the player's language.
    let tip = ModuleMessage {
        module: "first",
        id: "prompt-pass.tip",
        args: vec![
            ("local-key", Msg::hud_library().into()),
            ("total", 12345.into()),
        ],
    };
    assert_eq!(registered.format(&tip.into()), "Bibliothèque 12,345");
    registered.clear_cache();
    assert_eq!(registered.clone().format(&pass("first")), "Premier");
    assert_eq!(FRENCH.load(Relaxed), 1);
    assert_eq!(ENGLISH.load(Relaxed), 1);
    assert_eq!(SECOND.load(Relaxed), 0);

    assert_eq!(registered.format(&pass("second")), "Second");
    assert_eq!(registered.format(&pass("missing")), "missing:prompt-pass");
    assert_eq!(registered.format(&Msg::prompt_pass()), "Passer");
    let missing = ModuleMessage {
        module: "second",
        id: "hud-library",
        args: vec![],
    };
    assert_eq!(registered.format(&missing.into()), "second:hud-library");
    assert_eq!(SECOND.load(Relaxed), 2);
}
