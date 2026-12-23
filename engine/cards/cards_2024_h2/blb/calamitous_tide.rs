// Generated from the card store by `just card header`: notes go below the end marker.
//! Calamitous Tide {4}{U}{U}
//! Sorcery
//!
//! Return up to two target creatures to their owners' hands. Draw two cards, then discard a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CalamitousTide
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
        .effect(&sequence(&[
            return_to_hand(target()),
            draw(you(), 2),
            discard(you(), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
