// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Sappers {1}{R}
//! Creature — Goblin, 1/1
//!
//! {R}{R}, {T}: Target creature you control can't be blocked this turn. Destroy it and this
//! creature at end of combat.
//! {R}{R}{R}{R}, {T}: Target creature you control can't be blocked this turn. Destroy it at end of
//! combat.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinSappers
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
                delay_with(2, target()),
            ])),
        Ability::activated(Cost::of(mana("{R}{R}{R}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
                delay_with(3, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(Objects::And(&Objects::Carried, &Objects::This))),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(carried_object())),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It), (1, Reference::Name)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
