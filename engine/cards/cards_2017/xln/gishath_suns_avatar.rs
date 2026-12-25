// Generated from the card store by `just card header`: notes go below the end marker.
//! Gishath, Sun's Avatar {5}{R}{G}{W}
//! Legendary Creature — Dinosaur Avatar, 7/6
//!
//! Vigilance, trample, haste
//! Whenever Gishath deals combat damage to a player, reveal that many cards from the top of your
//! library. Put any number of Dinosaur creature cards from among them onto the battlefield and the
//! rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GishathSunsAvatar
    .keywords(
        Keywords::HASTE
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Carried,
            take: Taken::ChooseRevealed(&Choose {
                count: u8::MAX,
                up_to: true,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Dinosaur),
                ]),
                to: PutTo::Battlefield { tapped: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Random),
        }),
    ])
    .card();
