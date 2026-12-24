// Generated from the card store by `just card header`: notes go below the end marker.
//! Anax and Cymede {1}{R}{W}
//! Legendary Creature — Human Soldier, 3/2
//!
//! First strike, vigilance
//! Heroic — Whenever you cast a spell that targets Anax and Cymede, creatures you control get +1/+1
//! and gain trample until end of turn.
// End of the generated card header.
// Provisional (unread d306a0b81795, rulings, ui): `just set debt` says what is left to settle.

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
