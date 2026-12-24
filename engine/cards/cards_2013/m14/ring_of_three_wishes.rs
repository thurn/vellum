// Generated from the card store by `just card header`: notes go below the end marker.
//! Ring of Three Wishes {5}
//! Artifact
//!
//! This artifact enters with three wish counters on it.
//! {5}, {T}, Remove a wish counter from this artifact: Search your library for a card, put that
//! card into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 6f86a21d1d85, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RingOfThreeWishes
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Wish,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(
            mana("{5}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Wish)],
        ))
        .effect(&search(you(), Filter::Any, Found::ToHand)),
    ])
    .card();
