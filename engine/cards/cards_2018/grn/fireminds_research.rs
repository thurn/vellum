// Generated from the card store by `just card header`: notes go below the end marker.
//! Firemind's Research {U}{R}
//! Enchantment
//!
//! Whenever you cast an instant or sorcery spell, put a charge counter on this enchantment.
//! {1}{U}, Remove two charge counters from this enchantment: Draw a card.
//! {1}{R}, Remove five charge counters from this enchantment: It deals 5 damage to any target.
// End of the generated card header.
// Provisional (unread 92d939ddd5e2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiremindsResearch
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of(
            mana("{1}{U}"),
            &[CostPart::remove_n(CounterKind::Charge, 2)],
        ))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::remove_n(CounterKind::Charge, 5)],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(5)),
    ])
    .card();
