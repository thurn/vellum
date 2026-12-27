// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyrannize {3}{B/R}{B/R}
//! Sorcery
//!
//! Target player discards their hand unless they pay 7 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tyrannize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&unless(
            &Effect::Discard {
                player: target_player(),
                count: Amount::Count(&hand_of(&target_player())),
            },
            target_player(),
            Cost::of_parts(&[CostPart::Life(7)]),
        ))])
    .card();
