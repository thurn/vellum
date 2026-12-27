// Generated from the card store by `just card header`: notes go below the end marker.
//! Impetuous Devils {2}{R}{R}
//! Creature — Devil, 6/1
//!
//! Trample, haste
//! When this creature attacks, up to one target creature defending player controls blocks it this
//! combat if able.
//! At the beginning of the end step, sacrifice this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImpetuousDevils
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlocksIfAble {
                        blockers: target(),
                        attackers: this(),
                    },
                    when: When::AsUsual,
                },
                Duration::EndOfCombat,
            )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
