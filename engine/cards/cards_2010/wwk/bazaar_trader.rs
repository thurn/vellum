// Generated from the card store by `just card header`: notes go below the end marker.
//! Bazaar Trader {1}{R}
//! Creature — Goblin, 1/1
//!
//! {T}: Target player gains control of target artifact, creature, or land you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BazaarTrader
    .abilities(&[Ability::activated(Cost::TAP)
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE).union(Types::LAND)),
                Filter::Whose(&Players::You),
            ])),
        ])
        .effect(&modify(
            nth_target(1),
            &[Modification::ControlBy(&target_player())],
            Duration::Indefinite,
        ))])
    .card();
