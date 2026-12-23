// Generated from the card store by `just card header`: notes go below the end marker.
//! Seasoned Warrenguard {W}
//! Creature — Rabbit Warrior, 1/2
//!
//! Whenever this creature attacks while you control a token, this creature gets +2/+0 until end of
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeasonedWarrenguard
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .triggers_while(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Token,
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
