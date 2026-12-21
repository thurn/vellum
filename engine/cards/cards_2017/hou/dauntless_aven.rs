// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauntless Aven {2}{W}
//! Creature — Bird Warrior, 2/1
//!
//! Flying
//! Whenever this creature attacks, untap target creature you control.
// End of the generated card header.
// Phase draft 3f92c024de77: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauntlessAven
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
