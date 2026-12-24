// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravelgill Duo {2}{U/B}
//! Creature — Merfolk Rogue Warrior, 2/1
//!
//! Whenever you cast a blue spell, this creature gets +1/+1 until end of turn.
//! Whenever you cast a black spell, this creature gains fear until end of turn. (It can't be
//! blocked except by artifact creatures and/or black creatures.)
// End of the generated card header.
// Provisional (unread e93f063ffd01, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravelgillDuo
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE))).effect(
            &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
        ),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLACK))).effect(
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::FEAR)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
