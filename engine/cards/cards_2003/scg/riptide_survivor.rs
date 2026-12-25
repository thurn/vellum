// Generated from the card store by `just card header`: notes go below the end marker.
//! Riptide Survivor {2}{U}
//! Creature — Human Wizard, 2/1
//!
//! Morph {1}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, discard two cards, then draw three cards.
// End of the generated card header.
// Provisional (unread baa39bcaf268, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiptideSurvivor
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .joined(&[vellum_card::Join::Then])
        .effect(&sequence(&[discard(you(), 2), draw(you(), 3)]))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{U}{U}")))])
    .card();
