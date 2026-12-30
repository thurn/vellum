// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightmare Unmaking {3}{B}{B}
//! Sorcery
//!
//! Choose one —
//! • Exile each creature with power greater than the number of cards in your hand.
//! • Exile each creature with power less than the number of cards in your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightmareUnmaking
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &exile(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::stat(
                    Stat::Power,
                    Comparison::MoreThan,
                    StatValue::Amount(&Amount::Count(&cards_in(
                        Zone::Hand,
                        &Players::You,
                        Filter::Any,
                    ))),
                ),
            ]))),
            &[],
        ),
        Mode::new(
            &exile(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::stat(
                    Stat::Power,
                    Comparison::LessThan,
                    StatValue::Amount(&Amount::Count(&cards_in(
                        Zone::Hand,
                        &Players::You,
                        Filter::Any,
                    ))),
                ),
            ]))),
            &[],
        ),
    ]))])
    .card();
