// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield Dancer {2}{W}
//! Creature — Human Rebel, 1/3
//!
//! {2}{W}: The next time target attacking creature would deal combat damage to this creature this
//! turn, that creature deals that damage to itself instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "... target attacking creature would deal combat damage to this creature".
const BY_TARGET_TO_THIS: &DamageMatch = &DamageMatch {
    source: Filter::OneOf(&Objects::Target(SpecIx::new(0))),
    to: Some(Recipients::Permanents(Objects::This)),
    combat: Some(true),
};

pub static CARD: CardDef = Printed::ShieldDancer
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{W}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&Effect::ReplaceDamage {
            matching: BY_TARGET_TO_THIS,
            rewrite: Rewrite::RedirectNextEvent {
                to: Recipients::Permanents(Objects::Target(SpecIx::new(0))),
                choose_source: false,
            },
            duration: Duration::EndOfTurn,
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
