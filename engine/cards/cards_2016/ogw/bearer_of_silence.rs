// Generated from the card store by `just card header`: notes go below the end marker.
//! Bearer of Silence {1}{B}
//! Creature — Eldrazi, 2/1
//!
//! Devoid (This card has no color.)
//! When you cast this spell, you may pay {1}{C}. If you do, target opponent sacrifices a creature.
//! ({C} represents colorless mana.)
//! Flying
//! This creature can't block.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BearerOfSilence
    .keywords(Keywords::DEVOID.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                may_pay(you(), mana("{1}{C}")),
                if_then(
                    if_you_do(),
                    &sacrifice_chosen(target_player(), Filter::Types(Types::CREATURE), 1),
                ),
            ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
