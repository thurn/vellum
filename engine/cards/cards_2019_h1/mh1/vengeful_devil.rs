// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Devil {1}{R}
//! Creature — Devil, 1/1
//!
//! Haste
//! Morbid — {T}: This creature deals 1 damage to any target. Activate only if a creature died this
//! turn.
// End of the generated card header.
// Provisional (unread ef2a44bf9111, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VengefulDevil
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();
