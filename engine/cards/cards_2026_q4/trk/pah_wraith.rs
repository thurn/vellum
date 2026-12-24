// Generated from the card store by `just card header`: notes go below the end marker.
//! Pah-Wraith {5}{R}{R}
//! Creature — Wraith, 4/4
//!
//! First strike, haste
//! Strange new worlds — Whenever this creature attacks, creatures you control get +X/+0 until end
//! of turn, where X is the number of differently named lands you control.
// End of the generated card header.
// Provisional (unread 0d07ae6dd513, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PahWraith
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::plus_pt_by(
                &Amount::Distinct(
                    Quality::Name,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();
