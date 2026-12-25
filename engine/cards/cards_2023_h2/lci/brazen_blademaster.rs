// Generated from the card store by `just card header`: notes go below the end marker.
//! Brazen Blademaster {2}{R}
//! Creature — Orc Pirate, 2/3
//!
//! Whenever this creature attacks while you control two or more artifacts, it gets +2/+1 until end
//! of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrazenBlademaster
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .triggers_while(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
