// Generated from the card store by `just card header`: notes go below the end marker.
//! The Mana Rig {3}
//! Legendary Artifact
//!
//! Whenever you cast a multicolored spell, create a tapped Powerstone token. (It's an artifact with
//! "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
//! {X}{X}{X}, {T}: Look at the top X cards of your library. Put up to two of them into your hand
//! and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::TheManaRig
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .effect(&create_tapped_tokens(you(), &POWERSTONE, 1)),
        Ability::activated(Cost::of(mana("{X}{X}{X}"), &[CostPart::TAP])).effect(&dig_looking(
            you(),
            Amount::X,
            Taken::Choose(&Choose {
                count: 2,
                up_to: true,
                filter: Filter::Any,
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
    ])
    .card()
    .creating(&[&POWERSTONE]);
