// Generated from the card store by `just card header`: notes go below the end marker.
//! Caustic Exhale {B}
//! Instant
//!
//! As an additional cost to cast this spell, behold a Dragon or pay {1}. (To behold a Dragon,
//! choose a Dragon you control or reveal a Dragon card from your hand.)
//! Target creature gets -3/-3 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CausticExhale
    .additional_cost(&[CostPart::OneOf(&[
        Cost::of_parts(&[CostPart::behold(&Filter::Subtype(Subtype::Dragon))]),
        Cost::mana(ManaCost::generic(1)),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        ))])
    .card();
