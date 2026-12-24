// Generated from the card store by `just card header`: notes go below the end marker.
//! Alacrian Jaguar {4}{G}
//! Creature — Cat Mount, 4/4
//!
//! Vigilance
//! Whenever this creature attacks while saddled, it gets +2/+2 until end of turn.
//! Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlacrianJaguar
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::saddle(1),
    ])
    .card();
