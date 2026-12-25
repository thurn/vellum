// Generated from the card store by `just card header`: notes go below the end marker.
//! Lithomantic Barrage {R}
//! Sorcery
//!
//! This spell can't be countered.
//! Lithomantic Barrage deals 1 damage to target creature or planeswalker. It deals 5 damage instead
//! if that target is white and/or blue.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WHITE_OR_BLUE: Filter = Filter::Colors(Colors::WHITE.union(Colors::BLUE));

pub static CARD: CardDef = Printed::LithomanticBarrage
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::Types(
                Types::CREATURE.union(Types::PLANESWALKER),
            )))
            .effect(&if_else(
                Condition::Is(target(), WHITE_OR_BLUE),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(5),
                },
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(1),
                },
            )),
    ])
    .card();
