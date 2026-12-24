// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterfront Bouncer {1}{U}
//! Creature — Merfolk Spellshaper, 1/1
//!
//! {U}, {T}, Discard a card: Return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread f9e3159b7684, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaterfrontBouncer
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&return_to_hand(target()))])
    .card();
