// Generated from the card store by `just card header`: notes go below the end marker.
//! Pirate Peddlers {2}{B}
//! Creature — Human Pirate, 2/2
//!
//! Deathtouch
//! Whenever you sacrifice another permanent, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread bd21c306f7b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiratePeddlers
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(
        &const { Trigger::sacrifices(Players::You, vellum_card::Subject::Another(Filter::Any)) },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
