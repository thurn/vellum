// Generated from the card store by `just card header`: notes go below the end marker.
//! Woolly Spider {1}{G}{G}
//! Creature — Spider, 2/3
//!
//! Reach (This creature can block creatures with flying.)
//! Whenever this creature blocks a creature with flying, this creature gets +0/+2 until end of
//! turn.
// End of the generated card header.
// Provisional (unread c10e6bfcc3aa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::blocks_a(
    &const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ])
    },
);

pub static CARD: CardDef = Printed::WoollySpider
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(0, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
