// Generated from the card store by `just card header`: notes go below the end marker.
//! Anax and Cymede {1}{R}{W}
//! Legendary Creature — Human Soldier, 3/2
//!
//! First strike, vigilance
//! Heroic — Whenever you cast a spell that targets Anax and Cymede, creatures you control get +1/+1
//! and gain trample until end of turn.
// End of the generated card header.
// Phase draft d306a0b81795: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnaxAndCymede
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
