// Generated from the card store by `just card header`: notes go below the end marker.
//! Make a Wish {3}{G}
//! Sorcery
//!
//! Return two cards at random from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MakeAWish
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_random_up_to(
            cards_in(Zone::Graveyard, &you(), Filter::Any),
            Amount::Fixed(2),
        ),
        return_to_hand(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
