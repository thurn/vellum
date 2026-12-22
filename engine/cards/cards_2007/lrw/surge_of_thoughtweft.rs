// Generated from the card store by `just card header`: notes go below the end marker.
//! Surge of Thoughtweft {1}{W}
//! Kindred Instant — Kithkin
//!
//! Creatures you control get +1/+1 until end of turn. If you control a Kithkin, draw a card.
// End of the generated card header.
// Phase draft ec58da12addd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurgeOfThoughtweft
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Kithkin),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &draw(you(), 1),
        ),
    ]))])
    .card();
