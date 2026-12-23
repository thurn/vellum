// Generated from the card store by `just card header`: notes go below the end marker.
//! Family Reunion {1}{W}
//! Instant
//!
//! Choose one —
//! • Creatures you control get +1/+1 until end of turn.
//! • Creatures you control gain hexproof until end of turn. (They can't be the targets of spells or
//! abilities your opponents control.)
// End of the generated card header.
// Phase draft 2965322a6ef6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FamilyReunion
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .card();
