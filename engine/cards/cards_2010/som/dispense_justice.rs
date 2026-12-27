// Generated from the card store by `just card header`: notes go below the end marker.
//! Dispense Justice {2}{W}
//! Instant
//!
//! Target player sacrifices an attacking creature of their choice.
//! Metalcraft — That player sacrifices two attacking creatures of their choice instead if you
//! control three or more artifacts.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You control three or more artifacts".
const METALCRAFT: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        yours(),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(3),
);
const ATTACKING: Filter = Filter::All(&[creature(), Filter::Attacking]);
pub static CARD: CardDef = Printed::DispenseJustice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&if_else(
            METALCRAFT,
            &sacrifice_chosen(target_player(), ATTACKING, 2),
            &sacrifice_chosen(target_player(), ATTACKING, 1),
        ))])
    .flavor_words(&[FlavorWord::instead_last(0, "Metalcraft")])
    .card();
