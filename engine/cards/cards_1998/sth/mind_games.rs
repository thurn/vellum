// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Games {U}
//! Instant
//!
//! Buyback {2}{U} (You may pay an additional {2}{U} as you cast this spell. If you do, put this
//! card into your hand as it resolves.)
//! Tap target artifact, creature, or land.
// End of the generated card header.
// Phase draft de0a9a4e42b2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindGames
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .casting(&[CastingOption::Buyback(mana("{2}{U}"))])
    .card();
