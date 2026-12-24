// Generated from the card store by `just card header`: notes go below the end marker.
//! Gisa and Geralf {2}{U}{B}
//! Legendary Creature — Human Wizard, 4/4
//!
//! When Gisa and Geralf enters, mill four cards.
//! Once during each of your turns, you may cast a Zombie creature spell from your graveyard.
// End of the generated card header.
// Provisional (unread 5296540ee5db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GisaAndGeralf
    .abilities(&[
        when_enters(&mill(you(), 4)),
        Ability::cast_from_graveyard_each_turn(&Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Zombie),
        ])),
    ])
    .card();
