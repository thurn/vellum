// Generated from the card store by `just card header`: notes go below the end marker.
//! Vassal's Duty {3}{W}
//! Enchantment
//!
//! {1}: The next 1 damage that would be dealt to target legendary creature you control this turn is
//! dealt to you instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const TO_TARGET: &DamageMatch = &DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Permanents(Objects::Target(SpecIx::new(0)))),
    combat: None,
};

pub static CARD: CardDef = Printed::VassalsDuty
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&Effect::ReplaceDamage {
            matching: TO_TARGET,
            rewrite: Rewrite::RedirectNext {
                amount: RedirectedAmount::Fixed(1),
                to: Recipients::Players(Players::You),
                choose_source: false,
            },
            duration: Duration::EndOfTurn,
        })])
    .card();
