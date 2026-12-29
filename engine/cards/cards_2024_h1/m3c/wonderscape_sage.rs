// Generated from the card store by `just card header`: notes go below the end marker.
//! Wonderscape Sage {1}{U}
//! Creature — Moonfolk Wizard, 1/3
//!
//! Flying
//! {T}, Return a land you control to its owner's hand: Draw a card. Then discard a card unless that
//! land had a nonbasic land type.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WonderscapeSage
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        ManaCost::NONE,
        &[
            CostPart::TAP,
            CostPart::return_to_hand(Filter::All(&[land(), yours()])),
        ],
    ))
    .effect(&sequence(&[
        draw(you(), 1),
        if_then(
            Condition::Not(&Condition::ReturnedLandHadNonbasicType),
            &discard(you(), 1),
        ),
    ]))])
    .card();
