// Generated from the card store by `just card header`: notes go below the end marker.
//! Metropolis Angel {2}{W}{U}
//! Creature — Angel Soldier, 3/1
//!
//! Flying
//! Whenever you attack with one or more creatures with counters on them, draw a card.
// End of the generated card header.
// Provisional (unread aac93675e2f2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::attack_with(
    Players::You,
    Filter::All(&[Filter::Types(Types::CREATURE), with_any_counter()]),
    Declared::at_least(1),
);

pub static CARD: CardDef = Printed::MetropolisAngel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1))])
    .card();
