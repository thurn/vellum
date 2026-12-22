// Generated from the card store by `just card header`: notes go below the end marker.
//! Murderous Compulsion {1}{B}
//! Sorcery
//!
//! Destroy target tapped creature.
//! Madness {1}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 5e9dc35fc525: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MurderousCompulsion
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&destroy(target())),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{1}{B}"))])
    .card();
