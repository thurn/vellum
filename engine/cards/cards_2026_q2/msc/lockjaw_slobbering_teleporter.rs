// Generated from the card store by `just card header`: notes go below the end marker.
//! Lockjaw, Slobbering Teleporter {1}{U}
//! Legendary Creature — Inhuman Dog Hero, 1/1
//!
//! Vigilance
//! At the beginning of combat on your turn, if you've cast a noncreature spell this turn, put a
//! +1/+1 counter on Lockjaw. When you do, Lockjaw and up to one other target creature you control
//! can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LockjawSlobberingTeleporter
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::CastSpellThisTurn(
                Players::You,
                &Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                reflexive(Condition::Did, 1),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                creature_you_control(),
            ).other())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(Objects::And(&Objects::This, &target())),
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
