// Generated from the card store by `just card header`: notes go below the end marker.
//! Pitiless Carnage {3}{B}
//! Sorcery
//!
//! Sacrifice any number of permanents you control, then draw that many cards.
//! Plot {1}{B}{B} (You may pay {1}{B}{B} and exile this card from your hand. Cast it as a sorcery
//! on a later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PitilessCarnage
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            choose_any_number(you(), permanents(yours()), Prompt::new(Purpose::Sacrifice)),
            sacrifice(those()),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
        Ability::plot(mana("{1}{B}{B}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
