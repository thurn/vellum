// Generated from the card store by `just card header`: notes go below the end marker.
//! Pardic Miner {1}{R}
//! Creature — Dwarf, 1/1
//!
//! Sacrifice this creature: Target player can't play lands this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PardicMiner
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::player())
        .effect(&change_rule(
            &RuleChange {
                players: target_player(),
                what: Governed::PlayLands,
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))])
    .card();
