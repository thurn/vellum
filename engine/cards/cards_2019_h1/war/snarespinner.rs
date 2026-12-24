// Generated from the card store by `just card header`: notes go below the end marker.
//! Snarespinner {1}{G}
//! Creature — Spider, 1/3
//!
//! Reach
//! Whenever this creature blocks a creature with flying, this creature gets +2/+0 until end of
//! turn.
// End of the generated card header.
// Provisional (unread cad1591f9a5c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::blocks_a(
    &const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ])
    },
);

pub static CARD: CardDef = Printed::Snarespinner
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
