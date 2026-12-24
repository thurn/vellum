// Generated from the card store by `just card header`: notes go below the end marker.
//! Thistledown Duo {2}{W/U}
//! Creature — Kithkin Soldier Wizard, 2/2
//!
//! Whenever you cast a white spell, this creature gets +1/+1 until end of turn.
//! Whenever you cast a blue spell, this creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 57783f888f8c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThistledownDuo
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::WHITE))).effect(
            &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
        ),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE))).effect(
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
