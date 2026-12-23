// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunpearl Kirin {1}{W}
//! Creature — Kirin, 2/1
//!
//! Flash
//! Flying
//! When this creature enters, return up to one other target nonland permanent you control to its
//! owner's hand. If it was a token, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunpearlKirin
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[when_enters(&sequence(&[
        return_to_hand(target()),
        if_then(Condition::Token(those()), &draw(you(), 1)),
    ]))
    .target(
        &TargetSpec::up_to_one(TargetKind::Permanent, Filter::All(&[nonland(), yours()])).other(),
    )])
    .card();
