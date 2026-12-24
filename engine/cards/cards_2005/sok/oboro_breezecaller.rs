// Generated from the card store by `just card header`: notes go below the end marker.
//! Oboro Breezecaller {1}{U}
//! Creature — Moonfolk Wizard, 1/1
//!
//! Flying
//! {2}, Return a land you control to its owner's hand: Untap target land.
// End of the generated card header.
// Provisional (unread 80d275c18466, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OboroBreezecaller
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
    .effect(&Effect::Untap(target()))])
    .card();
