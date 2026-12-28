// Generated from the card store by `just card header`: notes go below the end marker.
//! Ward of Piety {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! {1}{W}: The next 1 damage that would be dealt to enchanted creature this turn is dealt to any
//! target instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const TO_ENCHANTED: &DamageMatch = &DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Permanents(Objects::AttachedTo)),
    combat: None,
};

pub static CARD: CardDef = Printed::WardOfPiety
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::any_target())
            .effect(&Effect::ReplaceDamage {
                matching: TO_ENCHANTED,
                rewrite: Rewrite::RedirectNext {
                    amount: RedirectedAmount::Fixed(1),
                    to: Recipients::target(SpecIx::new(0)),
                    choose_source: false,
                },
                duration: Duration::EndOfTurn,
            }),
    ])
    .card();
