// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian Gladewalker {1}{G}
//! Creature — Shapeshifter, 1/1
//!
//! Changeling (This card is every creature type.)
//! When this creature enters, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 3e4c4d5e5664, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianGladewalker
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
