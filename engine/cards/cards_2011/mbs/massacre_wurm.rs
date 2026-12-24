// Generated from the card store by `just card header`: notes go below the end marker.
//! Massacre Wurm {3}{B}{B}{B}
//! Creature — Phyrexian Wurm, 6/5
//!
//! When this creature enters, creatures your opponents control get -2/-2 until end of turn.
//! Whenever a creature an opponent controls dies, that player loses 2 life.
// End of the generated card header.
// Provisional (unread 51e85370415b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::MassacreWurm
    .abilities(&[
        when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&TRIGGER_0).effect(&lose_life(Players::ControllerOf(that_card()), 2)),
    ])
    .card();
