// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogg Sentry {R}
//! Creature — Goblin Warrior, 1/1
//!
//! Whenever an opponent casts a spell, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 6f792e20d238: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::MoggSentry
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any)).effect(
                &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
            ),
        ])
        .card();
