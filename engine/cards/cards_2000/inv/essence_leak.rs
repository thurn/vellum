// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Leak {U}
//! Enchantment — Aura
//!
//! Enchant permanent
//! As long as enchanted permanent is red or green, it has "At the beginning of your upkeep,
//! sacrifice this permanent unless you pay its mana cost."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceLeak
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::RED.union(Colors::GREEN)),
            )),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::ItsManaCost]),
        )),
    ])
    .card();
