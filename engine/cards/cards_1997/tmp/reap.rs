// Generated from the card store by `just card header`: notes go below the end marker.
//! Reap {1}{G}
//! Instant
//!
//! Return up to X target cards from your graveyard to your hand, where X is the number of black
//! permanents target opponent controls as you cast this spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLACK_PERMANENTS: Amount = Amount::Count(&permanents_controlled_by(
    &target_player(),
    Filter::Colors(Colors::BLACK),
));

pub static CARD: CardDef = Printed::Reap
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::opponent(),
            TargetSpec::up_to_amount(
                &BLACK_PERMANENTS,
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ),
        ])
        .effect(&return_to_hand(nth_target(1)))])
    .card();
