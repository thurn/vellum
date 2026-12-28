// Generated from the card store by `just card header`: notes go below the end marker.
//! Remand {1}{U}
//! Instant
//!
//! Counter target spell. If that spell is countered this way, put it into its owner's hand instead
//! of into that player's graveyard.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Remand
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[counter_to_hand(target()), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Spell)),
        (1, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
