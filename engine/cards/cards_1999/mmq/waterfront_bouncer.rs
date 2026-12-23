// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterfront Bouncer {1}{U}
//! Creature — Merfolk Spellshaper, 1/1
//!
//! {U}, {T}, Discard a card: Return target creature to its owner's hand.
// End of the generated card header.
// Phase draft f9e3159b7684: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaterfrontBouncer
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&return_to_hand(target()))])
    .card();
