// Generated from the card store by `just card header`: notes go below the end marker.
//! Natural Selection {G}
//! Instant
//!
//! Look at the top three cards of target player's library, then put them back in any order. You may
//! have that player shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturalSelection
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::Dig {
                player: you(),
                library: Some(&target_player()),
                look: Amount::Fixed(3),
                take: Taken::None,
                top: 0,
                top_optional: false,
                rest: LibraryRest::Top,
            },
            may(you(), &shuffle(target_player())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
