// Generated from the card store by `just card header`: notes go below the end marker.
//! Crimson Roc {4}{R}
//! Creature — Bird, 2/2
//!
//! Flying
//! Whenever this creature blocks a creature without flying, this creature gets +1/+0 and gains
//! first strike until end of turn.
// End of the generated card header.
// Provisional (unread ae51893887b8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::blocks_a(
    &const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ])
    },
);

pub static CARD: CardDef = Printed::CrimsonRoc
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
