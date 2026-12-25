// Generated from the card store by `just card header`: notes go below the end marker.
//! Ezuri's Archers {G}
//! Creature — Elf Archer, 1/2
//!
//! Reach (This creature can block creatures with flying.)
//! Whenever this creature blocks a creature with flying, this creature gets +3/+0 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 31c370eb62c4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::blocks_a(
    &const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ])
    },
);

pub static CARD: CardDef = Printed::EzurisArchers
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(3, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
