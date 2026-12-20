// Generated from the card store by `just card header`: notes go below the end marker.
//! Death in the Family {1}{B}
//! Instant
//!
//! Exile target creature with mana value 3 or less.
// End of the generated card header.
// Phase draft 43f5bba21351: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathInTheFamily
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
        ))
        .effect(&exile(target()))])
    .card();
