// Generated from the card store by `just card header`: notes go below the end marker.
//! Tattermunge Duo {2}{R/G}
//! Creature — Goblin Warrior Shaman, 2/3
//!
//! Whenever you cast a red spell, this creature gets +1/+1 until end of turn.
//! Whenever you cast a green spell, this creature gains forestwalk until end of turn. (It can't be
//! blocked as long as defending player controls a Forest.)
// End of the generated card header.
// Provisional (unread 7af17cac18f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TattermungeDuo
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::RED))).effect(
            &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
        ),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::GREEN))).effect(
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::FORESTWALK)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
