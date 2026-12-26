// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhythm of the Wild {1}{R}{G}
//! Enchantment
//!
//! Creature spells you control can't be countered.
//! Nontoken creatures you control have riot. (They enter with your choice of a +1/+1 counter or
//! haste.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhythmOfTheWild
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Counter(Objects::All {
                zone: Zone::Stack,
                filter: Filter::Types(Types::CREATURE),
            }),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), yours(), nontoken()])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::riot()])
    .card();
