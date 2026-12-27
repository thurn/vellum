// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic Putrescence {2}{B}
//! Enchantment — Aura
//!
//! Enchant artifact
//! Whenever enchanted artifact becomes tapped, its controller gets a poison counter.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelicPutrescence
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&add_player_counters(
                controller_of(that_card()),
                CounterKind::Poison,
                1,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
