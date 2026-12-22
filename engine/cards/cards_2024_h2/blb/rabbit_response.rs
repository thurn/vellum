// Generated from the card store by `just card header`: notes go below the end marker.
//! Rabbit Response {2}{W}{W}
//! Instant
//!
//! Creatures you control get +2/+1 until end of turn. If you control a Rabbit, scry 2. (Look at the
//! top two cards of your library, then put any number of them on the bottom and the rest on top in
//! any order.)
// End of the generated card header.
// Phase draft ec94e751f14a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RabbitResponse
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        ),
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Rabbit),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &scry(you(), 2),
        ),
    ]))])
    .card();
