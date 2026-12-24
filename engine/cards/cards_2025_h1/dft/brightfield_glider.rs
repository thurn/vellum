// Generated from the card store by `just card header`: notes go below the end marker.
//! Brightfield Glider {W}
//! Creature — Possum Mount, 1/1
//!
//! Vigilance
//! Whenever this creature attacks while saddled, it gets +1/+2 and gains flying until end of turn.
//! Saddle 3 (Tap any number of other creatures you control with total power 3 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrightfieldGlider
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&modify(
                this(),
                &[
                    Modification::ModifyPt(1, 2),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            )),
        Ability::saddle(3),
    ])
    .card();
