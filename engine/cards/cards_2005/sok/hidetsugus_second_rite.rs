// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidetsugu's Second Rite {3}{R}
//! Instant
//!
//! If target player has exactly 10 life, Hidetsugu's Second Rite deals 10 damage to that player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HidetsugusSecondRite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&if_then(
            Condition::Compare(
                Amount::Life(target_player()),
                Comparison::Equal,
                Amount::Fixed(10),
            ),
            &deal_damage_to(target_player(), 10),
        ))])
    .card();
