// Generated from the card store by `just card header`: notes go below the end marker.
//! Plan the Heist {2}{U}{U}
//! Sorcery
//!
//! Surveil 3 if you have no cards in hand. Then draw three cards. (To surveil 3, look at the top
//! three cards of your library, then put any number of them into your graveyard and the rest on top
//! of your library in any order.)
//! Plot {3}{U} (You may pay {3}{U} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanTheHeist
    .abilities(&[
        Ability::spell()
            .joined(&[vellum_card::Join::StopThen])
            .effect(&sequence(&[
                if_then(
                    Condition::Compare(
                        Amount::Count(&hand_of(&Players::You)),
                        Comparison::Equal,
                        Amount::Fixed(0),
                    ),
                    &surveil(you(), 3),
                ),
                draw(you(), 3),
            ])),
        Ability::plot(mana("{3}{U}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
