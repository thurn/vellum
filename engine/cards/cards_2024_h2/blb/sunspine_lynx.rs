// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunspine Lynx {2}{R}{R}
//! Creature — Elemental Cat, 5/4
//!
//! Players can't gain life.
//! Damage can't be prevented.
//! When this creature enters, it deals damage to each player equal to the number of nonbasic lands
//! that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BY_NONBASIC_LANDS: [(Recipients, Amount); 1] = [(
    Recipients::Players(Players::EachPlayer),
    Amount::Count(&permanents_controlled_by(
        &Players::ThatPlayer,
        nonbasic_land(),
    )),
)];

pub static CARD: CardDef = Printed::SunspineLynx
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PreventDamage { combat_only: false },
            when: When::Never,
        }),
        when_enters(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &BY_NONBASIC_LANDS,
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
