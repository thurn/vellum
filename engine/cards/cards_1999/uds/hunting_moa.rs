// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunting Moa {2}{G}
//! Creature — Bird Beast, 3/2
//!
//! Echo {2}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters or dies, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 6e322218fdd2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = add_counters(target(), CounterKind::PlusOne, 1);

pub static CARD: CardDef = Printed::HuntingMoa
    .abilities(&[
        Ability::echo(mana("{2}{G}")),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::creature())
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
