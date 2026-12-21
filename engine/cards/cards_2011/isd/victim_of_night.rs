// Generated from the card store by `just card header`: notes go below the end marker.
//! Victim of Night {B}{B}
//! Instant
//!
//! Destroy target non-Vampire, non-Werewolf, non-Zombie creature.
// End of the generated card header.
// Phase draft 58069991c46b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VictimOfNight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Vampire)),
                Filter::Not(&Filter::Subtype(Subtype::Werewolf)),
                Filter::Not(&Filter::Subtype(Subtype::Zombie)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
