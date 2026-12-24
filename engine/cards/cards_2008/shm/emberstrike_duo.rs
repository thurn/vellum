// Generated from the card store by `just card header`: notes go below the end marker.
//! Emberstrike Duo {1}{B/R}
//! Creature — Elemental Warrior Shaman, 1/1
//!
//! Whenever you cast a black spell, this creature gets +1/+1 until end of turn.
//! Whenever you cast a red spell, this creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread d2684d2f19a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmberstrikeDuo
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLACK))).effect(
            &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
        ),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::RED))).effect(
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
