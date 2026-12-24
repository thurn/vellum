// Generated from the card store by `just card header`: notes go below the end marker.
//! Kickoff Celebrations {1}{R}
//! Enchantment
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! When this enchantment enters, you may discard a card. If you do, draw two cards.
//! Max speed — Sacrifice this enchantment: Creatures and Vehicles you control gain haste until end
//! of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KickoffCelebrations
    .abilities(&[
        Ability::start_your_engines(),
        when_enters(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 2)),
        ])),
        Ability::max_speed(
            Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
                permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Vehicle),
                    ]),
                    yours(),
                ])),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            )),
        ),
    ])
    .card();
