//! The printed slots of sticker sheets 1 to 16: each sheet's ticket costs and powers and
//! toughnesses, as its insert prints them, and the rules text of both ability stickers.

use vellum_card::{SheetId, StickerFace};

/// A sheet's number, the ticket costs of its two ability stickers, and its two power and toughness
/// stickers as cost, power and toughness.
type Printed = (u8, [u8; 2], [(u8, i16, i16); 2]);

const SHEETS: [Printed; 16] = [
    (1, [2, 5], [(2, 1, 4), (3, 5, 3)]),
    (2, [2, 5], [(2, 5, 1), (3, 3, 6)]),
    (3, [2, 3], [(2, 2, 3), (6, 10, 10)]),
    (4, [2, 3], [(2, 1, 5), (4, 7, 4)]),
    (5, [2, 3], [(2, 4, 2), (4, 6, 6)]),
    (6, [2, 4], [(2, 3, 3), (3, 6, 2)]),
    (7, [2, 3], [(2, 4, 1), (5, 8, 7)]),
    (8, [2, 3], [(2, 3, 2), (4, 4, 7)]),
    (9, [2, 3], [(2, 2, 4), (4, 5, 6)]),
    (10, [2, 4], [(2, 1, 5), (3, 5, 4)]),
    (11, [2, 3], [(2, 1, 4), (5, 6, 8)]),
    (12, [2, 3], [(2, 2, 4), (5, 7, 7)]),
    (13, [2, 4], [(2, 3, 2), (3, 5, 4)]),
    (14, [2, 3], [(3, 4, 5), (4, 8, 4)]),
    (15, [2, 4], [(2, 5, 1), (3, 3, 5)]),
    (16, [2, 4], [(2, 3, 3), (3, 2, 6)]),
];

#[test]
fn sheets_1_to_16_have_their_printed_slots() {
    for (number, abilities, sizes) in SHEETS {
        let id = SheetId::new(number);
        let entry = vellum_cards::sheet(id).expect("a file for the sheet");
        assert!(entry.abilities.iter().all(|a| !a.is_empty()), "{number}");
        let mut names = Vec::new();
        let mut art = Vec::new();
        for slot in 0..SheetId::SLOTS {
            let sticker = id.sticker(slot);
            match sticker.face {
                StickerFace::Name(name) => {
                    assert_eq!((slot < 3, sticker.tickets), (true, 0), "{number} {slot}");
                    names.push(name);
                }
                StickerFace::Art(place) => {
                    assert_eq!(sticker.tickets, 0, "{number} {slot}");
                    art.push((slot, place));
                }
                StickerFace::Ability(_) => {
                    let place = usize::from(slot - SheetId::FIRST_ABILITY);
                    assert_eq!(sticker.tickets, abilities[place], "{number} {slot}");
                    assert!(id.ability_text(slot).is_some_and(|t| !t.is_empty()));
                }
                StickerFace::PowerToughness(power, toughness) => {
                    let place = usize::from(slot - 8);
                    assert_eq!(
                        (sticker.tickets, power, toughness),
                        sizes[place],
                        "{number}"
                    );
                }
            }
        }
        assert!(
            names.len() == 3 && names.iter().all(|n| !n.is_empty()),
            "{number} {names:?}"
        );
        assert_eq!(art, [(3, 0), (4, 1), (5, 2)], "{number}");
    }
}
