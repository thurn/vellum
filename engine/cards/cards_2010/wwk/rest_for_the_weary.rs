// Generated from the card store by `just card header`: notes go below the end marker.
//! Rest for the Weary {1}{W}
//! Instant
//!
//! Target player gains 4 life.
//! Landfall — If you had a land enter the battlefield under your control this turn, that player
//! gains 8 life instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestForTheWeary
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&if_else(
            Condition::Compare(
                Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &gain_life(target_player(), 8),
            &gain_life(target_player(), 4),
        ))])
    .flavor_words(&[FlavorWord::instead_if(0, "Landfall")])
    .card();
