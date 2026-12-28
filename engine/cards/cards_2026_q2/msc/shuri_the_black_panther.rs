// Generated from the card store by `just card header`: notes go below the end marker.
//! Shuri, the Black Panther {G}{W}
//! Legendary Creature — Human Noble Hero, 2/3
//!
//! Lifelink
//! Whenever Shuri attacks, draw a card if you control three or more artifacts. Then if you control
//! six or more artifacts, creatures you control get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShuriTheBlackPanther
    .keywords(Keywords::LIFELINK)
    .abilities(&[whenever_attacks(&sequence(&[
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ),
            &draw(you(), 1),
        ),
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(6),
            ),
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
