// Generated from the card store by `just card header`: notes go below the end marker.
//! Day of Black Sun {X}{B}{B}
//! Sorcery
//!
//! Each creature with mana value X or less loses all abilities until end of turn. Destroy those
//! creatures.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DayOfBlackSun
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                creature(),
                Filter::Stat {
                    stat: Stat::ManaValue,
                    cmp: Comparison::AtMost,
                    value: StatValue::X,
                },
            ])),
            &[Modification::LoseAllAbilities],
            Duration::EndOfTurn,
        ),
        destroy(those()),
    ]))])
    .card();
