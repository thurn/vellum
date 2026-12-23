// Generated from the card store by `just card header`: notes go below the end marker.
//! Combat Tutorial {2}{U}
//! Sorcery
//!
//! Target player draws two cards. Put a +1/+1 counter on up to one target creature you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CombatTutorial
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to_one(TargetKind::Permanent, creature_you_control()),
        ])
        .effect(&sequence(&[
            draw(target_player(), 2),
            add_counters(nth_target(1), CounterKind::PlusOne, 1),
        ]))])
    .card();
