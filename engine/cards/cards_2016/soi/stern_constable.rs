// Generated from the card store by `just card header`: notes go below the end marker.
//! Stern Constable {W}
//! Creature — Human Soldier, 1/1
//!
//! {T}, Discard a card: Tap target creature.
// End of the generated card header.
// Phase draft a2fadf13804d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SternConstable
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .target(&TargetSpec::creature())
    .effect(&Effect::Tap(target()))])
    .card();
