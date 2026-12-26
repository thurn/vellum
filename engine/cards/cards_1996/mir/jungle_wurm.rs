// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungle Wurm {3}{G}{G}
//! Creature — Wurm, 5/5
//!
//! Whenever this creature becomes blocked, it gets -1/-1 until end of turn for each creature
//! blocking it beyond the first.
// End of the generated card header.
// Provisional (unread 0fa0b1518e06, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JungleWurm
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::minus_pt_by(
                &Amount::Difference(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::InCombatWith(CombatSide::Blocking, &this()),
                    ]))),
                    &Amount::Fixed(1),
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
