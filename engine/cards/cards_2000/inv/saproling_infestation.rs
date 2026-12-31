// Generated from the card store by `just card header`: notes go below the end marker.
//! Saproling Infestation {1}{G}
//! Enchantment
//!
//! Whenever a player kicks a spell, you create a 1/1 green Saproling creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SaprolingInfestation
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, Filter::WasKicked))
            .effect(&create_tokens(you(), &SAPROLING, 1)),
    ])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
