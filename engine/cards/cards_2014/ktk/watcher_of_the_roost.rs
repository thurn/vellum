// Generated from the card store by `just card header`: notes go below the end marker.
//! Watcher of the Roost {2}{W}
//! Creature — Bird Soldier, 2/1
//!
//! Flying
//! Morph—Reveal a white card in your hand. (You may cast this card face down as a 2/2 creature for
//! {3}. Turn it face up any time for its morph cost.)
//! When this creature is turned face up, you gain 2 life.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WatcherOfTheRoost
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&gain_life(you(), 2))])
    .casting(&[CastingOption::Morph(Cost::part(&CostPart::reveal(
        Filter::Colors(Colors::WHITE),
    )))])
    .card();
