// Generated from the card store by `just card header`: notes go below the end marker.
//! Osteomancer Adept {1}{B}
//! Creature — Squirrel Warlock, 2/2
//!
//! Deathtouch
//! {T}: Until end of turn, you may cast creature spells from your graveyard by foraging in addition
//! to paying their other costs. If you cast a spell this way, that creature enters with a finality
//! counter on it. (To forage, exile three cards from your graveyard or sacrifice a Food. If a
//! creature with a finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BY_FORAGING: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastFromGraveyard {
        spells: creature(),
        parts: &[CostPart::FORAGE],
        enters_with: Some(CounterKind::Finality),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::OsteomancerAdept
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::activated(Cost::TAP).effect(&Effect::ChangeRule {
        rule: &BY_FORAGING,
        duration: Duration::EndOfTurn,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
