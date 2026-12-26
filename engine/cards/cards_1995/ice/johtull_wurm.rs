// Generated from the card store by `just card header`: notes go below the end marker.
//! Johtull Wurm {5}{G}
//! Creature — Wurm, 6/6
//!
//! Whenever this creature becomes blocked, it gets -2/-1 until end of turn for each creature
//! blocking it beyond the first.
// End of the generated card header.
// Provisional (unread cbe2f5f6771d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JohtullWurm
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::minus_pt_by(
                &Amount::Times(
                    2,
                    &Amount::Difference(
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::InCombatWith(CombatSide::Blocking, &this()),
                        ]))),
                        &Amount::Fixed(1),
                    ),
                ),
                &Amount::Difference(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::InCombatWith(CombatSide::Blocking, &this()),
                    ]))),
                    &Amount::Fixed(1),
                ),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
