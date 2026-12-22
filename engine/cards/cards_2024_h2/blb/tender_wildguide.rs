// Generated from the card store by `just card header`: notes go below the end marker.
//! Tender Wildguide {1}{G}
//! Creature — Possum Druid, 2/2
//!
//! Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! {T}: Add one mana of any color.
//! {T}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 8279f79d4df4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TenderWildguide
    .abilities(&[
        Ability::offspring(),
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .casting(&[CastingOption::Offspring(mana("{2}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();
