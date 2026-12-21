// Generated from the card store by `just card header`: notes go below the end marker.
//! Vagrant Plowbeasts {5}{G}{W}
//! Creature — Beast, 6/6
//!
//! {1}: Regenerate target creature with power 5 or greater.
// End of the generated card header.
// Phase draft ae748902043f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VagrantPlowbeasts
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(5)]),
        ))
        .effect(&regenerate(target()))])
    .card();
