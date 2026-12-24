// Generated from the card store by `just card header`: notes go below the end marker.
//! Venomsac Lagac {1}{G}
//! Creature — Lizard Mount, 2/1
//!
//! Deathtouch
//! Whenever this creature attacks while saddled, it gets +0/+3 until end of turn.
//! Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenomsacLagac
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(0, 3)],
                Duration::EndOfTurn,
            )),
        Ability::saddle(2),
    ])
    .card();
