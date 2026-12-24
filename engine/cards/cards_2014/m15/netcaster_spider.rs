// Generated from the card store by `just card header`: notes go below the end marker.
//! Netcaster Spider {2}{G}
//! Creature — Spider, 2/3
//!
//! Reach (This creature can block creatures with flying.)
//! Whenever this creature blocks a creature with flying, this creature gets +2/+0 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 36bb0927bc1d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::blocks_a(
    &const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ])
    },
);

pub static CARD: CardDef = Printed::NetcasterSpider
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
