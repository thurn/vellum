// Generated from the card store by `just card header`: notes go below the end marker.
//! Temple of the Dragon Queen
//! Land
//!
//! As this land enters, you may reveal a Dragon card from your hand. This land enters tapped unless
//! you revealed a Dragon card this way or you control a Dragon.
//! As this land enters, choose a color.
//! {T}: Add one mana of the chosen color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempleOfTheDragonQueen
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal_or_control(
            &Filter::Subtype(Subtype::Dragon),
        )),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
