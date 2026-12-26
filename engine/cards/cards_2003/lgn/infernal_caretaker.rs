// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Caretaker {3}{B}
//! Creature — Human Cleric, 2/2
//!
//! Morph {3}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, return all Zombie cards from all graveyards to their
//! owners' hands.
// End of the generated card header.
// Provisional (unread e21a038f7e7e, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernalCaretaker
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&return_to_hand(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Subtype(Subtype::Zombie),
        })),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{B}")))])
    .card();
