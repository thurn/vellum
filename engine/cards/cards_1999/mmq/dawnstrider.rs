// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnstrider {1}{G}
//! Creature — Dryad Spellshaper, 1/1
//!
//! {G}, {T}, Discard a card: Prevent all combat damage that would be dealt this turn.
// End of the generated card header.
// Provisional (unread bced2066e14c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dawnstrider
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&prevent_damage(
        Recipients::Both(
            Players::EachPlayer,
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Any,
            },
        ),
        Prevention::All,
        None,
        PreventSide::To,
        true,
    ))])
    .card();
