// Generated from the card store by `just card header`: notes go below the end marker.
//! Pathbreaker Ibex {4}{G}{G}
//! Creature — Goat, 3/3
//!
//! Whenever this creature attacks, creatures you control gain trample and get +X/+X until end of
//! turn, where X is the greatest power among creatures you control.
// End of the generated card header.
// Provisional (unread 93224805090e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PathbreakerIbex
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::pt_by(
                    &Amount::Greatest(
                        Stat::Power,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                    &Amount::Greatest(
                        Stat::Power,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                    PtSigns::Plus,
                ),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
