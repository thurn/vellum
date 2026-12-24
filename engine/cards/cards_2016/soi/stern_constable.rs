// Generated from the card store by `just card header`: notes go below the end marker.
//! Stern Constable {W}
//! Creature — Human Soldier, 1/1
//!
//! {T}, Discard a card: Tap target creature.
// End of the generated card header.
// Provisional (unread a2fadf13804d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SternConstable
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .target(&TargetSpec::creature())
    .effect(&Effect::Tap(target()))])
    .card();
