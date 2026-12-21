// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Withering {4}{B}{B}
//! Instant
//!
//! Destroy target nonblack creature.
//! Madness {B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 4a604f675053: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkWithering
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{B}"))])
    .card();
