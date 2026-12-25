// Generated from the card store by `just card header`: notes go below the end marker.
//! Pilgrim of the Ages {2}{W}
//! Creature — Spirit, 2/1
//!
//! When this creature enters, you may search your library for a basic Plains card, reveal it, put
//! it into your hand, then shuffle.
//! {6}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 32a343d275cd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PilgrimOfTheAges
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            ),
        )),
        Ability::activated(Cost::mana(mana("{6}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();
