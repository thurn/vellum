// Generated from the card store by `just card header`: notes go below the end marker.
//! Safehold Duo {3}{G/W}
//! Creature — Elf Warrior Shaman, 2/4
//!
//! Whenever you cast a green spell, this creature gets +1/+1 until end of turn.
//! Whenever you cast a white spell, this creature gains vigilance until end of turn.
// End of the generated card header.
// Provisional (unread f85e1ac86e6a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SafeholdDuo
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::GREEN))).effect(
            &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
        ),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::WHITE))).effect(
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
