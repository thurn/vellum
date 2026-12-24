// Generated from the card store by `just card header`: notes go below the end marker.
//! Pillage the Bog {B}{G}
//! Sorcery
//!
//! Look at the top X cards of your library, where X is twice the number of lands you control. Put
//! one of them into your hand and the rest on the bottom of your library in a random order.
//! Plot {1}{B}{G} (You may pay {1}{B}{G} and exile this card from your hand. Cast it as a sorcery
//! on a later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PillageTheBog
    .abilities(&[
        Ability::spell().where_x().effect(&dig_looking(
            you(),
            Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
            ),
            taken_into_hand(1),
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
        Ability::plot(mana("{1}{B}{G}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
