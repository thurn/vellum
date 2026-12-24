// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolarian Sentinel {3}{U}
//! Creature — Human Spellshaper, 1/3
//!
//! Flying
//! {U}, {T}, Discard a card: Return target permanent you control to its owner's hand.
// End of the generated card header.
// Provisional (unread e2df5002ce0e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TolarianSentinel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Whose(&Players::You),
    ))
    .effect(&return_to_hand(target()))])
    .card();
