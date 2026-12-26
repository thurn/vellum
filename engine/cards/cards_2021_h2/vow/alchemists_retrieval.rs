// Generated from the card store by `just card header`: notes go below the end marker.
//! Alchemist's Retrieval {U}
//! Instant
//!
//! Cleave {1}{U} (You may cast this spell for its cleave cost. If you do, remove the words in
//! square brackets.)
//! Return target nonland permanent [you control] to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlchemistsRetrieval
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                nonland(),
                Filter::Whose(&Players::You),
            ])))
            .effect(&return_to_hand(target())),
        Ability::spell()
            .target(&TargetSpec::permanent(nonland()))
            .effect(&return_to_hand(target())),
    ])
    .casting(&[CastingOption::cleave(mana("{1}{U}"), 1)])
    .card();
