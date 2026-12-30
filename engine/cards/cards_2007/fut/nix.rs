// Generated from the card store by `just card header`: notes go below the end marker.
//! Nix {U}
//! Instant
//!
//! Counter target spell if no mana was spent to cast it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nix
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_then(
            Condition::Compare(
                Amount::Paid(PaidAmount::ManaSpent(target())),
                Comparison::Equal,
                Amount::Fixed(0),
            ),
            &counter(target()),
        ))])
    .wordings(&[Wording::of(0).says_condition_last()])
    .card();
