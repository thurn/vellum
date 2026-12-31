//! Sticker sheets 25 to 32 against their inserts: each slot's ticket cost and identity.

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
