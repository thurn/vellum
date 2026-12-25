// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldberry, River-Daughter {1}{U}
//! Legendary Creature — Nymph, 1/3
//!
//! {T}: Move a counter of each kind not on Goldberry from another target permanent you control onto
//! Goldberry.
//! {U}, {T}: Move one or more counters from Goldberry onto another target permanent you control. If
//! you do, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldberryRiverDaughter
    .abilities(&[
        Ability::activated(Cost::TAP)
            .targeting(&[TargetSpec::permanent(yours()).other()])
            .effect(&move_one_of_each_missing_counter(target(), this())),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .targeting(&[TargetSpec::permanent(yours()).other()])
            .effect(&sequence(&[
                move_some_counters(this(), target()),
                if_then(Condition::Did, &draw(you(), 1)),
            ])),
    ])
    .card();
