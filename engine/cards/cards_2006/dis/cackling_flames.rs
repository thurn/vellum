// Generated from the card store by `just card header`: notes go below the end marker.
//! Cackling Flames {3}{R}
//! Instant
//!
//! Cackling Flames deals 3 damage to any target.
//! Hellbent — Cackling Flames deals 5 damage instead if you have no cards in hand.
// End of the generated card header.
// Provisional (unread 383eab4d9b53, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CacklingFlames
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            ),
            &deal_damage_to_any_target(5),
            &deal_damage_to_any_target(3),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::instead_last(0, "Hellbent")])
    .card();
