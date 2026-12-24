// Generated from the card store by `just card header`: notes go below the end marker.
//! Ishai, Ojutai Dragonspeaker {2}{W}{U}
//! Legendary Creature — Bird Monk, 1/1
//!
//! Flying
//! Whenever an opponent casts a spell, put a +1/+1 counter on Ishai.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread 25b93b142c4f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IshaiOjutaiDragonspeaker
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
