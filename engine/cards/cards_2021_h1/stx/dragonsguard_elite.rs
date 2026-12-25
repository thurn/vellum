// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonsguard Elite {1}{G}
//! Creature — Human Druid, 2/2
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, put a +1/+1 counter on this
//! creature.
//! {4}{G}{G}: Double the number of +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (unread 1807b2e6f526, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonsguardElite
    .abilities(&[
        Ability::triggered(&const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) })
            .magecraft()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{4}{G}{G}")))
            .effect(&double_counters(this(), CounterKind::PlusOne)),
    ])
    .card();
