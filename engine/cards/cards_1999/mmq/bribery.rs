// Generated from the card store by `just card header`: notes go below the end marker.
//! Bribery {3}{U}{U}
//! Sorcery
//!
//! Search target opponent's library for a creature card and put that card onto the battlefield
//! under your control. Then that player shuffles.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Found;

// A search's own "put it onto the battlefield" leaves the card under its owner's control, so
// the search keeps the card and the next instruction puts it under yours.
pub static CARD: CardDef = Printed::Bribery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::SearchZones {
                searcher: you(),
                owner: &target_player(),
                zones: &[Zone::Library],
                filter: Filter::Types(Types::CREATURE),
                count: Amount::Fixed(1),
                found: Found::KeepWithoutShuffle,
                either: false,
            },
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
            shuffle(target_player()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
