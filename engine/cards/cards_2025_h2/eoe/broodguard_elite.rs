// Generated from the card store by `just card header`: notes go below the end marker.
//! Broodguard Elite {X}{G}{G}
//! Creature — Insect Knight, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! When this creature leaves the battlefield, put its counters on target creature you control.
//! Warp {X}{G} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BroodguardElite
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&put_counters_of(this(), target())),
    ])
    .casting(&[CastingOption::warp(mana("{X}{G}"))])
    .card();
