// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Firesinger {2}{R}
//! Creature — Dwarf Bard, 2/3
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Seething Song {2}{R}
//! Instant
//!
//! Add {R}{R}{R}{R}{R}.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BlazingFiresingerSeethingSong,
    PrintedShape::BlazingFiresinger,
    &[
        Printed::BlazingFiresinger.abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::SeethingSong.abilities(&[Ability::spell().effect(&add_mana_of_kind(
            you(),
            ManaColor::Red,
            Amount::Fixed(5),
        ))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::BlazingFiresingerSeethingSong;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Seething Song pays for a five-mana spell")
        .hand(P0, &[CARD_NAME, Card::LavaAxe])
        .battlefield(P0, &[Card::Mountain; 6])
        .interaction(&[Card::LavaAxe])
        .actions(&[
            ME.casts("Blazing Firesinger"),
            Resolve,
            ME.casts_face("Seething Song", FaceIx::BACK),
            Resolve,
            ME.casts(Card::LavaAxe),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(15),
        ])];
}
