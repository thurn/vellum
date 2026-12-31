// Generated from the card store by `just card header`: notes go below the end marker.
//! Soltari Guerrillas {2}{R}{W}
//! Creature — Soltari Soldier, 3/2
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! {0}: The next time this creature would deal combat damage to an opponent this turn, it deals
//! that damage to target creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TO_AN_OPPONENT: DamageMatch = DamageMatch {
    source: Filter::OneOf(&Objects::This),
    to: Some(Recipients::Players(Players::EachOpponent)),
    combat: Some(true),
};

pub static CARD: CardDef = Printed::SoltariGuerrillas
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::activated(Cost::mana(mana("{0}")))
        .target(&TargetSpec::creature())
        .effect(&Effect::ReplaceDamage {
            matching: &TO_AN_OPPONENT,
            rewrite: Rewrite::RedirectNextEvent {
                to: Recipients::Permanents(target()),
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
