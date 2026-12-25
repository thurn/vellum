// Generated from the card store by `just card header`: notes go below the end marker.
//! Malamet Battle Glyph {G}
//! Sorcery
//!
//! Choose target creature you control and target creature you don't control. If the creature you
//! control entered this turn, put a +1/+1 counter on it. Then those creatures fight each other.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalametBattleGlyph
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
        ])
        .effect(&sequence(&[
            if_then(
                Condition::EnteredThisTurn(target()),
                &add_counters(target(), CounterKind::PlusOne, 1),
            ),
            fight(target(), nth_target(1)),
        ]))])
    .card();
