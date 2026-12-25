// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcish Siegemaster {2}{R}
//! Creature — Orc Soldier, 0/5
//!
//! Trample
//! Other Orcs and Goblins you control have trample.
//! Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest power
//! among creatures you control.
// End of the generated card header.
// Provisional (unread 93b58991ff5a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrcishSiegemaster
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Orc),
                    Filter::Subtype(Subtype::Goblin),
                ]),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Greatest(
                        Stat::Power,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
