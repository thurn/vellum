// Generated from the card store by `just card header`: notes go below the end marker.
//! Civic Gardener {1}{G}
//! Creature — Human Citizen, 2/2
//!
//! Whenever this creature attacks, untap target creature or land.
// End of the generated card header.
// Phase draft e40c2687a8c0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CivicGardener
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
