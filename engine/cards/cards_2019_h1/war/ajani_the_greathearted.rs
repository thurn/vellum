// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani, the Greathearted {2}{G}{W}
//! Legendary Planeswalker — Ajani, loyalty 5
//!
//! Creatures you control have vigilance.
//! +1: You gain 3 life.
//! −2: Put a +1/+1 counter on each creature you control and a loyalty counter on each other
//! planeswalker you control.
// End of the generated card header.
// Provisional (unread 3458381b7209, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AjaniTheGreathearted
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::activated(Cost::loyalty(1)).effect(&gain_life(you(), 3)),
        Ability::activated(Cost::loyalty(-2)).effect(&sequence(&[
            add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ),
            add_counters(
                Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                ]))),
                CounterKind::Loyalty,
                1,
            ),
        ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::AndShared])])
    .card();
