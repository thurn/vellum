// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic Bane {1}{B}{B}
//! Enchantment — Aura
//!
//! Enchant artifact
//! Enchanted artifact has "At the beginning of your upkeep, you lose 2 life."
// End of the generated card header.
// Provisional (unread 1b56ccebc0ae, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelicBane
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&lose_life(you(), 2)),
    ])
    .card();
