// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterlogged Teachings {3}{U/B}
//! Instant
//!
//! Search your library for an instant card or a card with flash, reveal it, put it into your hand,
//! then shuffle.
//!
//! Inundated Archive
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U} or {B}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::WaterloggedTeachings,
    PrintedShape::WaterloggedTeachings,
    &[
        Printed::WaterloggedTeachings.abilities(&[Ability::spell().effect(&search(
            you(),
            Filter::AnyOf(&[
                Filter::Types(Types::INSTANT),
                Filter::Keywords(Keywords::FLASH),
            ]),
            Found::RevealToHand,
        ))]),
        Printed::InundatedArchive.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet {
                colors: 0b00_0110,
                amount: 1,
            }),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
