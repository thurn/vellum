// Generated from the card store by `just card header`: notes go below the end marker.
//! Self-Reflection {4}{U}{U}
//! Sorcery
//!
//! Create a token that's a copy of target creature you control.
//! Flashback {3}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft c4dbf6ac55b3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelfReflection
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&create_copy(you(), target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{U}"),
        parts: &[],
    }])
    .card();
