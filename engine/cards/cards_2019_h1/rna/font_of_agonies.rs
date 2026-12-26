// Generated from the card store by `just card header`: notes go below the end marker.
//! Font of Agonies {B}
//! Enchantment
//!
//! Whenever you pay life, put that many blood counters on this enchantment.
//! {1}{B}, Remove four blood counters from this enchantment: Destroy target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FontOfAgonies
    .abilities(&[
        Ability::triggered(&Trigger::pays_life(Players::You)).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::Blood,
            count: Amount::Carried,
        }),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::remove_n(CounterKind::Blood, 4)],
        ))
        .target(&TargetSpec::creature())
        .effect(&destroy(target())),
    ])
    .card();
