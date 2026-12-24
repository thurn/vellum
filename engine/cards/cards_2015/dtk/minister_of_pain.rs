// Generated from the card store by `just card header`: notes go below the end marker.
//! Minister of Pain {2}{B}
//! Creature — Human Shaman, 2/3
//!
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, creatures your opponents control get -1/-1 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 786daaca79f4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinisterOfPain
    .abilities(&[
        Ability::exploit(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Exploits,
                    vellum_card::Subject::This,
                )
            },
        )
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
