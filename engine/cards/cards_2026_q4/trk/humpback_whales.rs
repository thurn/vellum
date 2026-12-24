// Generated from the card store by `just card header`: notes go below the end marker.
//! Humpback Whales {4}{U}{U}
//! Creature — Whale, 5/6
//!
//! Vigilance, ward {2} (Whenever this creature becomes the target of a spell or ability an opponent
//! controls, counter it unless that player pays {2}.)
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 042f28ac36c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HumpbackWhales
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
        Ability::ward(Cost::mana(mana("{2}"))),
    ])
    .card();
