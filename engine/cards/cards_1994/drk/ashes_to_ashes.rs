// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashes to Ashes {1}{B}{B}
//! Sorcery
//!
//! Exile two target nonartifact creatures. Ashes to Ashes deals 5 damage to you.
// End of the generated card header.
// Phase draft d309faf174f4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshesToAshes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
            ]),
        ))
        .effect(&sequence(&[exile(target()), deal_damage_to(you(), 5)]))])
    .card();
