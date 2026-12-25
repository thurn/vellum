// Generated from the card store by `just card header`: notes go below the end marker.
//! Spawn-Gang Commander {3}{R}{R}
//! Creature — Eldrazi Goblin, 2/2
//!
//! Devoid (This card has no color.)
//! When you cast this spell, create three 0/1 colorless Eldrazi Spawn creature tokens with
//! "Sacrifice this token: Add {C}."
//! {1}{C}, Sacrifice an Eldrazi: This creature deals 2 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::SpawnGangCommander
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&create_tokens(you(), &ELDRAZI_SPAWN, 3)),
        Ability::activated(Cost::of(
            mana("{1}{C}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Eldrazi))],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2)),
    ])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
