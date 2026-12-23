// Generated from the card store by `just card header`: notes go below the end marker.
//! Shattered Wings {2}{G}
//! Sorcery
//!
//! Destroy target artifact, enchantment, or creature with flying. Surveil 1. (Look at the top card
//! of your library. You may put it into your graveyard.)
// End of the generated card header.
// Phase draft 44c984d12619: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShatteredWings
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), surveil(you(), 1)]))])
    .card();
