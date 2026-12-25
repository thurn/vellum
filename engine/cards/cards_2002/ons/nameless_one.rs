// Generated from the card store by `just card header`: notes go below the end marker.
//! Nameless One {3}{U}
//! Creature — Wizard Avatar, */*
//!
//! Nameless One's power and toughness are each equal to the number of Wizards on the battlefield.
//! Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 088350c54b0f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NamelessOne
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::Subtype(Subtype::Wizard))),
            &Amount::Count(&permanents(Filter::Subtype(Subtype::Wizard))),
        )],
    })])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{U}")))])
    .card();
