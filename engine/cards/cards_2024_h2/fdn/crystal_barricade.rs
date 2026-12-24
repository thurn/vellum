// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal Barricade {1}{W}
//! Artifact Creature — Wall, 0/4
//!
//! Defender (This creature can't attack.)
//! You have hexproof. (You can't be the target of spells or abilities your opponents control.)
//! Prevent all noncombat damage that would be dealt to other creatures you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

static OTHERS: DamageMatch = DamageMatch {
    to: Some(Recipients::Permanents(Objects::Other(&permanents(
        Filter::All(&[creature(), Filter::Whose(&Players::You)]),
    )))),
    combat: Some(false),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::CrystalBarricade
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::HEXPROOF),
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&OTHERS),
            rewrite: Rewrite::PreventAll,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
