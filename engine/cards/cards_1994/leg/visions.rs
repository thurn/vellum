// Generated from the card store by `just card header`: notes go below the end marker.
//! Visions {W}
//! Sorcery
//!
//! Look at the top five cards of target player's library. You may then have that player shuffle
//! that library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Visions
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            look_at(you(), top_of_library(&target_player(), 5)),
            may(you(), &shuffle(target_player())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
