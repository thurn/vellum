// Generated from the card store by `just card header`: notes go below the end marker.
//! Rabid Elephant {4}{G}
//! Creature — Elephant, 3/4
//!
//! Whenever this creature becomes blocked, it gets +2/+2 until end of turn for each creature
//! blocking it.
// End of the generated card header.
// Provisional (unread 2f6e1f606b37, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RabidElephant
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::InCombatWith(CombatSide::Blocking, &this()),
                    ]))),
                ),
                &Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::InCombatWith(CombatSide::Blocking, &this()),
                    ]))),
                ),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
