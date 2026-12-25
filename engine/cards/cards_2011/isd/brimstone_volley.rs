// Generated from the card store by `just card header`: notes go below the end marker.
//! Brimstone Volley {2}{R}
//! Instant
//!
//! Brimstone Volley deals 3 damage to any target.
//! Morbid — Brimstone Volley deals 5 damage instead if a creature died this turn.
// End of the generated card header.
// Provisional (unread 12c6141e2b47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrimstoneVolley
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&if_else(
            Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &deal_damage_to_any_target(5),
            &deal_damage_to_any_target(3),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::instead_last(0, "Morbid")])
    .card();
