//! Sticker sheets 25 to 32 against their inserts: each slot's ticket cost and identity, and the
//! rules text of the abilities a sheet file binds.

use vellum_card::{SheetId, StickerFace};

/// A sheet's number, the tickets of its two abilities, and the tickets, power and toughness of
/// its two power and toughness stickers, as the insert prints them.
type Printed = (u8, [u8; 2], [(u8, i16, i16); 2]);

const PRINTED: [Printed; 8] = [
    (25, [2, 4], [(2, 3, 3), (3, 6, 2)]),
    (26, [2, 3], [(2, 2, 4), (5, 8, 7)]),
    (27, [2, 3], [(2, 4, 1), (4, 6, 6)]),
    (28, [2, 5], [(2, 4, 2), (4, 5, 6)]),
    (29, [2, 3], [(2, 3, 2), (5, 6, 8)]),
    (30, [2, 4], [(2, 1, 5), (3, 4, 4)]),
    (31, [2, 4], [(2, 2, 4), (3, 7, 2)]),
    (32, [2, 4], [(2, 4, 1), (3, 3, 6)]),
];

#[test]
fn sheets_25_to_32_have_the_printed_slots_and_costs() {
    for (number, abilities, sizes) in PRINTED {
        let sheet = SheetId::new(number);
        for slot in 0..SheetId::SLOTS {
            let sticker = sheet.sticker(slot);
            let at = format!("sheet {number}, slot {slot}");
            match (slot, sticker.face) {
                (0..=2, StickerFace::Name(word)) => {
                    assert!(!word.is_empty() && !word.contains(' '), "{at}: {word:?}");
                    assert_eq!(sticker.tickets, 0, "{at}");
                }
                (3..=5, StickerFace::Art(place)) => {
                    assert_eq!((sticker.tickets, place), (0, slot - 3), "{at}");
                }
                (6..=7, StickerFace::Ability(_)) => {
                    assert_eq!(sticker.tickets, abilities[usize::from(slot - 6)], "{at}");
                }
                (8..=9, StickerFace::PowerToughness(power, toughness)) => {
                    let printed = sizes[usize::from(slot - 8)];
                    assert_eq!((sticker.tickets, power, toughness), printed, "{at}");
                }
                (_, face) => panic!("{at} holds {face:?}"),
            }
        }
    }
}

/// Where an insert and the renderer word one rule differently. Sheet 27's die replacement is said
/// as Bamboozling Beeble says it, and sheets 28 and 32 print the older form of "enters". With no
/// card to read, the renderer calls the bearer "this permanent", leaves out an ability word, and
/// says a granted keyword as a sentence.
const WORDINGS: [(&str, &str); 7] = [
    (", then you choose", " and you choose"),
    (
        "a creature enters under your control",
        "a creature you control enters",
    ),
    ("Whenever this creature", "Whenever this permanent"),
    ("block this creature", "block this permanent"),
    ("This creature gets", "This permanent gets"),
    ("Morbid — ", ""),
    ("Skulk", "This permanent has skulk."),
];

#[test]
fn sheets_25_to_32_render_the_text_of_their_inserts() {
    let mut differing = Vec::new();
    for (number, ..) in PRINTED {
        let entry = vellum_cards::SHEETS[usize::from(number - 1)].expect("a sheet file");
        for (place, abilities) in (0u8..).zip(entry.abilities) {
            let rendered: Vec<String> = abilities
                .iter()
                .map(|ability| {
                    // The insert's text is kept without reminder text.
                    let text = vellum_card_text::render_ability(ability);
                    text.split(" (").next().unwrap_or_default().to_owned()
                })
                .collect();
            let slot = SheetId::FIRST_ABILITY + place;
            let printed = SheetId::new(number).ability_text(slot);
            let expected = printed.map(|printed| {
                WORDINGS
                    .iter()
                    .fold(printed.to_owned(), |text, (old, new)| {
                        text.replace(old, new)
                    })
            });
            let rendered = Some(rendered.join(", "));
            if rendered != expected {
                differing.push((number, rendered, expected));
            }
        }
    }
    assert!(differing.is_empty(), "{differing:#?}");
}
