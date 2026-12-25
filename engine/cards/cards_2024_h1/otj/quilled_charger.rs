// Generated from the card store by `just card header`: notes go below the end marker.
//! Quilled Charger {3}{R}
//! Creature — Porcupine Mount, 4/3
//!
//! Whenever this creature attacks while saddled, it gets +1/+2 and gains menace until end of turn.
//! (It can't be blocked except by two or more creatures.)
//! Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuilledCharger
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&modify(
                this(),
                &[
                    Modification::ModifyPt(1, 2),
                    Modification::AddKeywords(Keywords::MENACE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::saddle(2),
    ])
    .card();
