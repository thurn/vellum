// Generated from the card store by `just card header`: notes go below the end marker.
//! Ma Chao, Western Warrior {3}{R}{R}
//! Legendary Creature — Human Soldier Warrior, 3/3
//!
//! Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
//! Whenever Ma Chao attacks alone, it can't be blocked this combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaChaoWesternWarrior
    .keywords(Keywords::HORSEMANSHIP)
    .abilities(&[Ability::triggered(
        &const { Trigger::attacks_alone(vellum_card::Subject::This, Players::You) },
    )
    .effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(this()),
            when: When::AsUsual,
        },
        Duration::EndOfCombat,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
