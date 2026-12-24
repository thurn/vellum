// Generated from the card store by `just card header`: notes go below the end marker.
//! Floodbringer {1}{U}
//! Creature — Moonfolk Wizard, 1/2
//!
//! Flying
//! {2}, Return a land you control to its owner's hand: Tap target land.
// End of the generated card header.
// Provisional (unread 0bd9fb9644d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Floodbringer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::return_to_hand(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Types(Types::LAND),
    ))
    .effect(&Effect::Tap(target()))])
    .card();
