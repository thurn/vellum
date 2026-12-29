// Generated from the card store by `just card header`: notes go below the end marker.
//! Mudbutton Cursetosser {B}
//! Creature — Goblin Warlock, 2/1
//!
//! As an additional cost to cast this spell, behold a Goblin or pay {2}. (To behold a Goblin,
//! choose a Goblin you control or reveal a Goblin card from your hand.)
//! This creature can't block.
//! When this creature dies, destroy target creature an opponent controls with power 2 or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MudbuttonCursetosser
    .additional_cost(&[CostPart::OneOf(&[
        Cost::of_parts(&[CostPart::behold(&Filter::Subtype(Subtype::Goblin))]),
        Cost::mana(ManaCost::generic(2)),
    ])])
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    power_at_most(2),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
