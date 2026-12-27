// Generated from the card store by `just card header`: notes go below the end marker.
//! Architects of Will {2}{U}{B}
//! Artifact Creature — Human Wizard, 3/3
//!
//! When this creature enters, look at the top three cards of target player's library, then put them
//! back in any order.
//! Cycling {U/B} ({U/B}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchitectsOfWill
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&Effect::Dig {
                player: you(),
                library: Some(&target_player()),
                look: Amount::Fixed(3),
                take: Taken::None,
                top: 0,
                top_optional: false,
                rest: LibraryRest::Top,
            }),
        Ability::cycling(mana("{U/B}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
