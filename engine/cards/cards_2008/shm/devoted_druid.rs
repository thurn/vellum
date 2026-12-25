// Generated from the card store by `just card header`: notes go below the end marker.
//! Devoted Druid {1}{G}
//! Creature — Elf Druid, 0/2
//!
//! {T}: Add {G}.
//! Put a -1/-1 counter on this creature: Untap this creature.
// End of the generated card header.
// Provisional (unread b483df6b974d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevotedDruid
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::of_parts(&[CostPart::This(CostAction::PutCounters(
            CounterKind::MinusOne,
            1,
        ))]))
        .effect(&Effect::Untap(this())),
    ])
    .card();
