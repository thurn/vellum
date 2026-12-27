// Generated from the card store by `just card header`: notes go below the end marker.
//! Stenchskipper {3}{B}
//! Creature — Elemental, 6/5
//!
//! Flying
//! At the beginning of the end step, if you control no Goblins, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 033d5772b8d4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stenchskipper
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&sacrifice(this())),
    ])
    .card();
