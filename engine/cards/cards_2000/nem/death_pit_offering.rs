// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Pit Offering {2}{B}{B}
//! Enchantment
//!
//! When this enchantment enters, sacrifice all creatures you control.
//! Creatures you control get +2/+2.
// End of the generated card header.
// Provisional (unread f0426bf1bdf4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathPitOffering
    .abilities(&[
        when_enters(&Effect::SacrificeChosen {
            player: you(),
            filter: Filter::Types(Types::CREATURE),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            distinct_types: Types::NONE,
            other: false,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card();
