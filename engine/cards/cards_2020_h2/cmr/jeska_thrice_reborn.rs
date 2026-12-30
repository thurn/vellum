// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeska, Thrice Reborn {2}{R}
//! Legendary Planeswalker — Jeska, loyalty 0
//!
//! Jeska enters with a loyalty counter on her for each time you've cast a commander from the
//! command zone this game.
//! 0: Choose target creature. Until your next turn, if that creature would deal combat damage to
//! one of your opponents, it deals triple that damage to that player instead.
//! −X: Jeska deals X damage to each of up to three targets.
//! Jeska, Thrice Reborn can be your commander.
//! Partner
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DamageMatch, Rewrite, SpecIx};

/// "Each time you've cast a commander from the command zone this game".
const CASTS: Amount = Amount::Times(1, &Amount::CommanderCasts(Players::You));

/// Combat damage that the target would deal to one of your opponents.
static BY_THE_TARGET: DamageMatch = DamageMatch {
    source: Filter::OneOf(&target()),
    to: Some(Recipients::Players(Players::EachOpponent)),
    combat: Some(true),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::JeskaThriceReborn
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Loyalty,
            &CASTS,
        )),
        Ability::activated(Cost::loyalty(0))
            .target(&TargetSpec::creature())
            .effect(&Effect::ReplaceDamage {
                matching: &BY_THE_TARGET,
                rewrite: Rewrite::Multiply(3),
                duration: Duration::UntilYourNextTurn,
            }),
        Ability::activated(Cost::loyalty_x())
            .target(&TargetSpec::any_target().range(0, 3))
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            }),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
