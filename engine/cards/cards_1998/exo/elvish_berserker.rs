// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Berserker {G}
//! Creature — Elf Berserker, 1/1
//!
//! Whenever this creature becomes blocked, it gets +1/+1 until end of turn for each creature
//! blocking it.
// End of the generated card header.
// Provisional (unread a66f32c5c6bc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishBerserker
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InCombatWith(CombatSide::Blocking, &this()),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InCombatWith(CombatSide::Blocking, &this()),
                ]))),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
