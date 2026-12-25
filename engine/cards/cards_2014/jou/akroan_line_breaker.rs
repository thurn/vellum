// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroan Line Breaker {2}{R}
//! Creature — Human Warrior, 2/1
//!
//! Heroic — Whenever you cast a spell that targets this creature, this creature gets +2/+0 and
//! gains intimidate until end of turn. (It can't be blocked except by artifact creatures and/or
//! creatures that share a color with it.)
// End of the generated card header.
// Provisional (unread e80d88e46b8f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkroanLineBreaker
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&modify(
                this(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::INTIMIDATE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
