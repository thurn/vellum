// Generated from the card store by `just card header`: notes go below the end marker.
//! Charm Peddler {W}
//! Creature — Human Spellshaper, 1/1
//!
//! {W}, {T}, Discard a card: The next time a source of your choice would deal damage to target
//! creature this turn, prevent that damage.
// End of the generated card header.
// Provisional (unread 9ac87b749b86, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CharmPeddler
    .abilities(&[Ability::activated(Cost::of(
        mana("{W}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&prevent_damage(
        Recipients::Permanents(target()),
        Prevention::NextTime,
        Some(&Filter::Any),
        PreventSide::To,
        false,
    ))])
    .card();
