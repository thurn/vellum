// Generated from the card store by `just card header`: notes go below the end marker.
//! Thistledown Players {2}{W}
//! Creature — Mouse Bard, 3/3
//!
//! Whenever this creature attacks, untap target nonland permanent.
// End of the generated card header.
// Phase draft 5f753394403f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThistledownPlayers
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
