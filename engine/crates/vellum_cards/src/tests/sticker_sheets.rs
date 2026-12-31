//! Every written sticker sheet's abilities render as the text of its ability stickers.

use vellum_card::{Face, SheetId, Types, card};
use vellum_card_text::render;

use vellum_cards::sheet;

/// What a sticker prints, and the same clause as the renderer words it.
const SAME_WORDS: &[(&str, &str)] = &[
    ("Add {2}", "Add {C}{C}"),
    (
        "Whenever a land enters under your control",
        "Whenever a land you control enters",
    ),
    (
        "Whenever a creature enters under your control",
        "Whenever a creature you control enters",
    ),
    ("this permanent", "this creature"),
    ("This permanent", "This creature"),
    (
        "Whenever this creature leaves the battlefield",
        "When this creature leaves the battlefield",
    ),
    ("Whenever this creature dies", "When this creature dies"),
    ("seven {TK}", "{TK}{TK}{TK}{TK}{TK}{TK}{TK}"),
    (", then you choose", " and you choose"),
    ("X is this creature's power", "X is its power"),
    (
        "This creature has protection from noncreature permanents as long as you control three \
         or more artifacts.",
        "As long as you control three or more artifacts, this creature has protection from \
         noncreature permanents.",
    ),
    ("counters on it.", "counters on this creature."),
    (
        "This creature gets +3/+3 as long as you have no cards in hand.",
        "As long as you have no cards in hand, this creature gets +3/+3.",
    ),
    (
        "It deals X damage divided as you choose among any number of target creatures, where X \
         is its power.",
        "It deals damage equal to its power divided as you choose among any number of target \
         creatures.",
    ),
    (
        "As long as seven or more cards are in your graveyard, this creature gets +4/+0 and has \
         trample.",
        "This creature gets +4/+0 and has trample as long as there are seven or more cards in \
         your graveyard.",
    ),
    (
        "target noncreature artifact you control becomes a 4/4 artifact creature with flying \
         until end of turn.",
        "until end of turn, target noncreature artifact you control becomes a 4/4 artifact \
         creature and gains flying.",
    ),
    (
        "Whenever a creature blocks this creature,",
        "Whenever this creature becomes blocked by a creature,",
    ),
];

/// A keyword sticker's keywords in one order. The renderer joins and orders them its own way.
fn keywords(text: &str) -> Vec<String> {
    let mut words: Vec<String> = text
        .to_lowercase()
        .replace(" and ", ", ")
        .split(", ")
        .map(str::to_owned)
        .collect();
    words.sort();
    words
}

/// The printed text in the words that a card's Oracle text uses today, without its ability word,
/// which a creature's face adds. A keyword sticker prints the keyword alone.
fn current(text: &str) -> String {
    let text = text.split_once(" — ").map_or(text, |(_, rest)| rest);
    SAME_WORDS
        .iter()
        .fold(text.to_owned(), |text, (old, new)| text.replace(old, new))
}

#[test]
fn every_written_sheet_renders_as_its_ability_stickers() {
    let mut wrong = Vec::new();
    for number in 1..=48 {
        let id = SheetId::new(number);
        let Some(entry) = sheet(id) else { continue };
        for (slot, abilities) in (SheetId::FIRST_ABILITY..).zip(entry.abilities) {
            let face = Face::EMPTY.types(Types::CREATURE).abilities(abilities);
            let text = render(&card("Test Creature", Box::leak(Box::new([face]))));
            let text = text.split_once(" — ").map_or(&*text, |(_, rest)| rest);
            let mut joined = String::new();
            for line in text.lines() {
                let line = line.split_once(" (").map_or(line, |(keyword, _)| keyword);
                let line = line.strip_prefix("This creature has ").unwrap_or(line);
                if !joined.is_empty() {
                    joined.push_str(if joined.ends_with('.') { " " } else { ", " });
                }
                joined.push_str(line);
            }
            let text = joined;
            let printed = current(id.ability_text(slot).unwrap());
            let rendered = text.trim_end_matches('.');
            // Only a sticker of keywords alone prints no period.
            let same = if printed.contains('.') {
                rendered.eq_ignore_ascii_case(printed.trim_end_matches('.'))
            } else {
                keywords(rendered) == keywords(&printed)
            };
            if !same {
                wrong.push(format!("sheet {number}: {text:?} for {printed:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn sheets_41_to_48_have_their_printed_ticket_costs() {
    // The two abilities, then the two powers and toughnesses. Names and pictures are free.
    let printed = [
        [2, 3, 2, 5],
        [2, 3, 2, 5],
        [2, 4, 2, 3],
        [2, 3, 2, 5],
        [2, 4, 2, 5],
        [2, 4, 2, 3],
        [2, 4, 2, 3],
        [2, 4, 2, 3],
    ];
    for (number, paid) in (41..).zip(printed) {
        let id = SheetId::new(number);
        assert!(sheet(id).is_some(), "sheet {number} has no file");
        let tickets = std::array::from_fn(|slot| id.sticker(u8::try_from(slot).unwrap()).tickets);
        let mut expected = [0; SheetId::SLOTS as usize];
        expected[usize::from(SheetId::FIRST_ABILITY)..].copy_from_slice(&paid);
        assert_eq!(tickets, expected, "sheet {number}");
    }
}
