// Generated from the card store by `just card header`: notes go below the end marker.
//! Éowyn, Lady of Rohan {2}{W}
//! Legendary Creature — Human Noble, 2/4
//!
//! At the beginning of combat on your turn, target creature gains your choice of first strike or
//! vigilance until end of turn. If that creature is equipped, it gains first strike and vigilance
//! until end of turn instead.
//! Equip abilities you activate cost {1} less to activate.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHOICE: [Modification; 2] = [
    Modification::AddKeywords(Keywords::FIRST_STRIKE),
    Modification::AddKeywords(Keywords::VIGILANCE),
];

pub static CARD: CardDef = Printed::EowynLadyOfRohan
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::creature())
            .effect(&if_else(
                Condition::Is(target(), Filter::Equipped),
                &modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE),
                    )],
                    Duration::EndOfTurn,
                ),
                &modify_by_choice(target(), &CHOICE, Duration::EndOfTurn),
            )),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 1,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Equip,
                targeting: None,
            },
        )),
    ])
    .card();
