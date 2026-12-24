// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogg Sentry {R}
//! Creature — Goblin Warrior, 1/1
//!
//! Whenever an opponent casts a spell, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 6f792e20d238, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::MoggSentry
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any)).effect(
                &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
            ),
        ])
        .card();
