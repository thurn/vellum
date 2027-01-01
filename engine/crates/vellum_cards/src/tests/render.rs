//! Every card renders to rules text.

use vellum_card::{CastingOption, Face, FlavorWord, RewritingKeyword, SheetId, StickerFace, Types};

use crate::CARDS;

/// Placeholder strings emitted by `vellum_card_text` when a face uses a Rust body or
/// references an ability or meld partner that could not be found.
const PLACEHOLDERS: &[&str] = &[
    "[custom ability]",
    "[an ability]",
    "[granted ability]",
    "[delayed ability]",
    "[reflexive ability]",
    "[its meld partner]",
    "[its meld result]",
    "[unsupported ",
];

/// A change to a loyalty cost can include a symbol such as `[+1]` in the rules text.
/// Check the text after each opening bracket so a symbol cannot hide another placeholder.
fn starts_loyalty_symbol(rest: &str) -> bool {
    let Some((symbol, _)) = rest.split_once(']') else {
        return false;
    };
    if symbol == "0" {
        return true;
    }
    let Some(amount) = symbol.strip_prefix(['+', '-', '\u{2212}']) else {
        return false;
    };
    amount == "X" || (!amount.is_empty() && amount.bytes().all(|b| b.is_ascii_digit()))
}

/// Every face must render without empty lines or unresolved placeholders. On most faces
/// only loyalty symbols use square brackets. Cleave also brackets the words it removes,
/// so on those faces we check for the known placeholders in `PLACEHOLDERS`.
#[test]
fn every_card_renders_to_rules_text() {
    for def in CARDS.cards().iter().chain(CARDS.from_store()) {
        for face in def.printed_face_ixs() {
            let text = vellum_card_text::render_face(def, face);
            let has_cleave = def.face(face).casting.iter().any(|option| {
                matches!(
                    option,
                    CastingOption::Rewritten {
                        keyword: RewritingKeyword::Cleave,
                        ..
                    }
                )
            });
            let has_placeholder = if has_cleave {
                PLACEHOLDERS
                    .iter()
                    .any(|placeholder| text.contains(placeholder))
            } else {
                text.split('[')
                    .skip(1)
                    .any(|rest| !starts_loyalty_symbol(rest))
            };
            assert!(
                !has_placeholder && !text.lines().any(str::is_empty),
                "{}: {text}",
                def.face_name(face)
            );
        }
    }
}

/// A range from one to two targets doesn't allow zero, and the targets said again are the
/// subject of their sentence.
#[test]
fn a_range_of_one_or_two_targets_renders_as_oracle_says_it() {
    let text = CARDS
        .cards()
        .iter()
        .flat_map(|def| def.printed_face_ixs().map(move |face| (def, face)))
        .find(|&(def, face)| def.face_name(face) == "Fancy Footwork")
        .map(|(def, face)| vellum_card_text::render_face(def, face));
    let text = text.expect("Fancy Footwork is implemented");
    assert!(
        text.contains("Untap one or two target creatures. They each get +2/+2"),
        "{text}"
    );
}

/// Sheets 33 to 40 print these ticket counts and sizes: the two ability stickers, then the two
/// power and toughness stickers. Their free stickers are three names and three pictures.
type Paid = ([u8; 2], [(u8, i16, i16); 2]);
const STICKERS: [Paid; 8] = [
    ([2, 3], [(2, 5, 1), (4, 4, 7)]),
    ([2, 5], [(2, 3, 2), (6, 10, 10)]),
    ([2, 5], [(2, 3, 3), (4, 6, 5)]),
    ([2, 4], [(2, 2, 3), (3, 7, 2)]),
    ([2, 4], [(3, 5, 3), (5, 7, 7)]),
    ([2, 3], [(2, 5, 1), (4, 4, 8)]),
    ([2, 4], [(2, 4, 1), (3, 2, 6)]),
    ([2, 3], [(2, 5, 1), (4, 7, 4)]),
];

#[test]
fn sheets_33_to_40_have_their_printed_costs_and_sizes_in_every_slot() {
    for (number, (abilities, sizes)) in (33..).zip(STICKERS) {
        let sheet = SheetId::new(number);
        for slot in 0..SheetId::SLOTS {
            let sticker = sheet.sticker(slot);
            let (tickets, matches) = match slot {
                0..3 => (
                    0,
                    matches!(sticker.face, StickerFace::Name(name) if !name.is_empty()),
                ),
                3..6 => (
                    0,
                    matches!(sticker.face, StickerFace::Art(art) if art == slot - 3),
                ),
                6..8 => (
                    abilities[usize::from(slot - 6)],
                    matches!(sticker.face, StickerFace::Ability(_)),
                ),
                _ => {
                    let (tickets, power, toughness) = sizes[usize::from(slot - 8)];
                    let printed = StickerFace::PowerToughness(power, toughness);
                    (
                        tickets,
                        format!("{:?}", sticker.face) == format!("{printed:?}"),
                    )
                }
            };
            assert!(matches, "sheet {number} slot {slot}: {:?}", sticker.face);
            assert_eq!(sticker.tickets, tickets, "sheet {number} slot {slot}");
        }
    }
}

/// The stickers that the renderer words another way with the same meaning: "its" for "this
/// creature's", "dies" spelled out for a permanent that need not be a creature (CR 700.4), and a
/// condition written before what it conditions.
const REWORDED: [&str; 3] = [
    "When this creature dies, you may put X +1/+1 counters on target creature, where X is its \
     power.",
    "When this permanent is put into a graveyard from the battlefield, return target noncreature, \
     nonland card from your graveyard to your hand.",
    "Metalcraft — As long as you control three or more artifacts, this permanent has protection \
     from noncreature permanents.",
];

#[test]
fn the_abilities_of_sheets_33_to_40_render_as_the_inserts_print_them() {
    let mut wrong = Vec::new();
    for number in 33..=40 {
        let sheet = SheetId::new(number);
        let entry = vellum_cards::sheet(sheet).expect("the sheet is written");
        for (place, &abilities) in entry.abilities.iter().enumerate() {
            let slot = SheetId::FIRST_ABILITY + u8::try_from(place).unwrap();
            let printed = sheet.ability_text(slot).unwrap();
            // A sticker says "this permanent" where the object need not be a creature.
            let types = if printed.contains("this permanent") || printed.contains("This permanent")
            {
                Types::NONE
            } else {
                Types::CREATURE
            };
            let words: &'static [FlavorWord] = if printed.starts_with("Metalcraft") {
                const { &[FlavorWord::new(0, "Metalcraft")] }
            } else {
                &[]
            };
            let face = Face::EMPTY
                .types(types)
                .abilities(abilities)
                .flavor_words(words);
            let rendered =
                vellum_card_text::render(&Box::leak(Box::new(face.named("Test Object"))).card());
            // The inserts' reminder text is not part of the sticker.
            let rendered = rendered.split(" (").next().unwrap().to_owned();
            if rendered != printed && !REWORDED.contains(&rendered.as_str()) {
                wrong.push(format!("{number}.{place}\n  {rendered}\n  {printed}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Tokens that arrive attacking without being tapped are not called tapped.
#[test]
fn untapped_attacking_tokens_render_as_attacking_only() {
    let text = CARDS
        .cards()
        .iter()
        .find(|def| def.name == "Parhelion II")
        .map(|def| vellum_card_text::render(def));
    let text = text.expect("Parhelion II is implemented");
    assert!(
        text.contains("creature tokens with flying and vigilance that are attacking."),
        "{text}"
    );
}
