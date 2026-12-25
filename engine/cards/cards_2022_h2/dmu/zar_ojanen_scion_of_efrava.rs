// Generated from the card store by `just card header`: notes go below the end marker.
//! Zar Ojanen, Scion of Efrava {3}{G}{W}
//! Legendary Creature — Cat Warrior, 4/4
//!
//! Domain — Whenever Zar Ojanen becomes tapped, put a +1/+1 counter on each creature you control
//! with toughness less than the number of basic land types among lands you control.
// End of the generated card header.
// Provisional (unread a068a22b6098, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZarOjanenScionOfEfrava
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .domain()
        .effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::stat(
                    Stat::Toughness,
                    Comparison::LessThan,
                    StatValue::Amount(&Amount::Distinct(
                        Quality::BasicLandType,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::LAND),
                            Filter::Whose(&Players::You),
                        ])),
                    )),
                ),
            ])),
            CounterKind::PlusOne,
            1,
        ))])
    .card();
