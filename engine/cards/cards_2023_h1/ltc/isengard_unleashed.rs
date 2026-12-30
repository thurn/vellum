// Generated from the card store by `just card header`: notes go below the end marker.
//! Isengard Unleashed {2}{R}{R}{R}
//! Sorcery
//!
//! Damage can't be prevented this turn. If a source you control would deal damage this turn to an
//! opponent or a permanent an opponent controls, it deals triple that damage instead.
//! Flashback {4}{R}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NO_PREVENTION: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::PreventDamage { combat_only: false },
    when: When::Never,
};

static FROM_YOURS_TO_OPPONENTS: DamageMatch = DamageMatch {
    source: Filter::Whose(&Players::You),
    to: Some(Recipients::Both(
        Players::EachOpponent,
        permanents(Filter::Whose(&Players::EachOpponent)),
    )),
    combat: None,
};

pub static CARD: CardDef = Printed::IsengardUnleashed
    .abilities(&[Ability::spell().effect(&sequence(&[
        change_rule(&NO_PREVENTION, Duration::EndOfTurn),
        Effect::ReplaceDamage {
            matching: &FROM_YOURS_TO_OPPONENTS,
            rewrite: Rewrite::Multiply(3),
            duration: Duration::EndOfTurn,
        },
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{R}{R}{R}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
