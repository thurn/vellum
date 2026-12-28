// Generated from the card store by `just card header`: notes go below the end marker.
//! Retether {3}{W}
//! Sorcery
//!
//! Return each Aura card from your graveyard to the battlefield. Only creatures can be enchanted
//! this way. (Aura cards that can't enchant a creature on the battlefield remain in your
//! graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Retether
    .abilities(&[Ability::spell().effect(&put_onto_attached(
        &onto_battlefield(cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Subtype(Subtype::Aura),
        )),
        &creature(),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
