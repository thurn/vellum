// Generated from the card store by `just card header`: notes go below the end marker.
//! Skullscorch {R}{R}
//! Sorcery
//!
//! Target player discards two cards at random unless that player has Skullscorch deal 4 damage to
//! them.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skullscorch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            may(target_player(), &deal_damage_to(target_player(), 4)),
            if_then(
                Condition::Not(&Condition::Did),
                &discard_at_random(target_player(), Amount::Fixed(2)),
            ),
        ]))])
    .card();
