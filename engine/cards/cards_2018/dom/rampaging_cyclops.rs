// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampaging Cyclops {3}{R}
//! Creature — Cyclops, 4/4
//!
//! This creature gets -2/-0 as long as two or more creatures are blocking it.
// End of the generated card header.
// Provisional (unread 86082a918f5a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampagingCyclops
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Blocking, &this()),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        modifications: &[Modification::ModifyPt(-2, 0)],
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
