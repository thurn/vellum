// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage of the Inward Eye {2}{U}{R}{W}
//! Creature — Djinn Wizard, 3/4
//!
//! Flying
//! Whenever you cast a noncreature spell, creatures you control gain lifelink until end of turn.
// End of the generated card header.
// Provisional (unread 74155969b922, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SageOfTheInwardEye
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
