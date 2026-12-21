// Generated from the card store by `just card header`: notes go below the end marker.
//! Abandon Reason {2}{R}
//! Instant
//!
//! Up to two target creatures each get +1/+0 and gain first strike until end of turn. (They deal
//! combat damage before creatures without first strike.)
//! Madness {1}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 94baff89bd1f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbandonReason
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{1}{R}"))])
    .card();
