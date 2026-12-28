// Generated from the card store by `just card header`: notes go below the end marker.
//! Custody Battle {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "At the beginning of your upkeep, target opponent gains control of this
//! creature unless you sacrifice a land."
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CustodyBattle
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&unless(
                &modify(
                    this(),
                    &[Modification::ControlBy(&target_player())],
                    Duration::Indefinite,
                ),
                you(),
                Cost::of_parts(&[CostPart::sacrifice(land())]),
            )),
    ])
    .card();
