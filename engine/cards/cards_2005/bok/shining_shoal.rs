// Generated from the card store by `just card header`: notes go below the end marker.
//! Shining Shoal {X}{W}{W}
//! Instant — Arcane
//!
//! You may exile a white card with mana value X from your hand rather than pay this spell's mana
//! cost.
//! The next X damage that a source of your choice would deal to you and/or creatures you control
//! this turn is dealt to any target instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// Damage to you and creatures you control.
const TO_YOURS: &DamageMatch = &DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Both(
        Players::You,
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        },
    )),
    combat: None,
};

pub static CARD: CardDef = Printed::ShiningShoal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&Effect::ReplaceDamage {
            matching: TO_YOURS,
            rewrite: Rewrite::RedirectNext {
                amount: RedirectedAmount::Of(&Amount::X),
                to: Recipients::target(SpecIx::new(0)),
                choose_source: true,
            },
            duration: Duration::EndOfTurn,
        })
        .x_from_cost()])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::exile(
            1,
            Zone::Hand,
            Filter::All(&[Filter::Colors(Colors::WHITE), mana_value_is_x()]),
        )],
    }])
    .card();
