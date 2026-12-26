// Generated from the card store by `just card header`: notes go below the end marker.
//! Voidmage Apprentice {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! Morph {2}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, counter target spell.
// End of the generated card header.
// Provisional (unread e88ee7c23ada, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidmageApprentice
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{U}{U}")))])
    .card();
