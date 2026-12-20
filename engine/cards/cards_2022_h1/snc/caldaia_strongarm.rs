// Generated from the card store by `just card header`: notes go below the end marker.
//! Caldaia Strongarm {4}{G}
//! Creature — Human Warrior, 2/3
//!
//! When this creature enters, put two +1/+1 counters on target creature.
//! Blitz {3}{G} (If you cast this spell for its blitz cost, it gains haste and "When this creature
//! dies, draw a card." Sacrifice it at the beginning of the next end step.)
// End of the generated card header.
// Phase draft 309ca0b42c55: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaldaiaStrongarm
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
        Ability::blitz(),
        Ability::BLITZ_DRAW,
    ])
    .casting(&[CastingOption::Blitz {
        cost: mana("{3}{G}"),
        parts: &[],
    }])
    .card();
