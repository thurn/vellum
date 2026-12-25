// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakish Heir {2}{R}
//! Creature — Vampire, 2/2
//!
//! Whenever a Vampire you control deals combat damage to a player, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread b68391fab0e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::RakishHeir
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Subtype(Subtype::Vampire),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&add_counters(that_card(), CounterKind::PlusOne, 1))])
    .card();
