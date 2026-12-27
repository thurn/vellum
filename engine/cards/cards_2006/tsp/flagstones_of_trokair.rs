// Generated from the card store by `just card header`: notes go below the end marker.
//! Flagstones of Trokair
//! Legendary Land
//!
//! {T}: Add {W}.
//! When Flagstones of Trokair is put into a graveyard from the battlefield, you may search your
//! library for a Plains card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread b672c9b587a8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlagstonesOfTrokair
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::triggered(&Trigger::DIES).effect(&may(
            you(),
            &search(
                you(),
                Filter::Subtype(Subtype::Plains),
                Found::OntoBattlefieldTapped,
            ),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
