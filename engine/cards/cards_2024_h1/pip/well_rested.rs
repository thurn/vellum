// Generated from the card store by `just card header`: notes go below the end marker.
//! Well Rested {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Whenever this creature becomes untapped, put two +1/+1 counters on it,
//! then you gain 2 life and draw a card. This ability triggers only once each turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WellRested
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .wordings(&[Wording::of_grant(0)
        .joined(&[Join::Then, Join::And])
        .refers(&[(2, Reference::It)])])
    .grants(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .triggers_once_each_turn()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 2),
            gain_life(you(), 2),
            draw(you(), 1),
        ]))])
    .card();
