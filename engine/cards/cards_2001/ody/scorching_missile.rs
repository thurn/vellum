// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorching Missile {3}{R}
//! Sorcery
//!
//! Scorching Missile deals 4 damage to target player or planeswalker.
//! Flashback {9}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 53ae1274ff38, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScorchingMissile
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(4))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{9}{R}"),
        parts: &[],
    }])
    .card();
