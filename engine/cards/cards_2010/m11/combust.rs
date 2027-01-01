// Generated from the card store by `just card header`: notes go below the end marker.
//! Combust {1}{R}
//! Instant
//!
//! This spell can't be countered.
//! Combust deals 5 damage to target white or blue creature. The damage can't be prevented.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WHITE_OR_BLUE_CREATURE: Filter = Filter::AnyOf(&[
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Colors(Colors::WHITE),
    ]),
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]),
]);

pub static CARD: CardDef = Printed::Combust
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::permanent(WHITE_OR_BLUE_CREATURE))
            .effect(&Effect::Damage(
                DamageInstruction::DealDamageUnpreventable {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(5),
                },
            )),
    ])
    .card();
