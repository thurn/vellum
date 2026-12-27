// Generated from the card store by `just card header`: notes go below the end marker.
//! Meadowboon {2}{W}{W}
//! Creature — Elemental, 3/3
//!
//! When this creature leaves the battlefield, put a +1/+1 counter on each creature target player
//! controls.
//! Evoke {3}{W} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Meadowboon
    .abilities(&[
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::player())
            .effect(&add_counters(
                permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
                CounterKind::PlusOne,
                1,
            )),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{3}{W}"),
        parts: &[],
    }])
    .card();
