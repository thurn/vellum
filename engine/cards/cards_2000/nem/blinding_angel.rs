// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinding Angel {3}{W}{W}
//! Creature — Angel, 2/4
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Whenever this creature deals combat damage to a player, that player skips their next combat
//! phase.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindingAngel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Keyword(
            &KeywordEffect::NextTime(NextTime::SkipPhase(that_player(), TurnPhase::Combat)),
        )),
    ])
    .card();
