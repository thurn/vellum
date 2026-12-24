// Generated from the card store by `just card header`: notes go below the end marker.
//! Medicine Bag {3}
//! Artifact
//!
//! {1}, {T}, Discard a card: Regenerate target creature.
// End of the generated card header.
// Provisional (unread 7c7de1999d35, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MedicineBag
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&regenerate(target()))])
    .card();
