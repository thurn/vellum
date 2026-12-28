// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning-Tree Bloodscale {2}{R}{G}
//! Creature — Lizard Berserker, 2/2
//!
//! Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1
//! counter on it.)
//! {2}{R}: Target creature can't block this creature this turn.
//! {2}{G}: Target creature blocks this creature this turn if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningTreeBloodscale
    .abilities(&[
        Ability::bloodthirst(1),
        Ability::activated(Cost::mana(mana("{2}{R}")))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &blocked_by(this(), BlockedBy::Matching(&Filter::OneOf(&target()))),
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{2}{G}")))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlocksIfAble {
                        blockers: target(),
                        attackers: this(),
                    },
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
