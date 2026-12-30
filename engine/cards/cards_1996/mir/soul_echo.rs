// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Echo {X}{W}{W}
//! Enchantment
//!
//! This enchantment enters with X echo counters on it.
//! You don't lose the game for having 0 or less life.
//! At the beginning of your upkeep, sacrifice this enchantment if there are no echo counters on it.
//! Otherwise, target opponent may choose that for each 1 damage that would be dealt to you until
//! your next upkeep, you remove an echo counter from this enchantment instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulEcho
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Echo,
            &Amount::X,
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::DONT_LOSE_AT_ZERO_LIFE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&if_else(
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Echo),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ),
                &sacrifice(this()),
                &may(
                    target_player(),
                    &remove_counters_instead_of_damage_to_you(
                        CounterKind::Echo,
                        Duration::UntilYourNextUpkeep,
                    ),
                ),
            )),
    ])
    .card();
