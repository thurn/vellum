// Generated from the card store by `just card header`: notes go below the end marker.
//! Ascendant Packleader {G}
//! Creature — Wolf, 2/1
//!
//! This creature enters with a +1/+1 counter on it if you control a permanent with mana value 4 or
//! greater.
//! Whenever you cast a spell with mana value 4 or greater, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AscendantPackleader
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                mana_value_at_least(4),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::triggered(&const { Trigger::casts(Players::You, mana_value_at_least(4)) })
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a four mana spell puts one counter on Ascendant Packleader")
                .interaction(&[Card::AirElemental])
                .battlefield(
                    P0,
                    &[
                        Card::AscendantPackleader,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[Card::AirElemental])
                .actions(&[
                    ME.casts(Card::AirElemental),
                    Resolve,
                    ME.pt(Card::AscendantPackleader, 3, 2),
                ]),
        ];
}
