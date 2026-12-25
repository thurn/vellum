// Generated from the card store by `just card header`: notes go below the end marker.
//! Frantic Firebolt {2}{R}
//! Instant
//!
//! Frantic Firebolt deals X damage to target creature, where X is 2 plus the number of cards in
//! your graveyard that are instant cards, sorcery cards, and/or have an Adventure.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of cards in your graveyard that are instant cards, sorcery cards, and/or have an
/// Adventure".
static COUNTED: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &you(),
    Filter::AnyOf(&[instant_or_sorcery(), Filter::HasAdventure]),
));

pub static CARD: CardDef = Printed::FranticFirebolt
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Plus(2, &COUNTED),
        })])
    .card();
