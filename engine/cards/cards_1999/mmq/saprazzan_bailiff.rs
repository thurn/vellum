// Generated from the card store by `just card header`: notes go below the end marker.
//! Saprazzan Bailiff {3}{U}{U}
//! Creature — Merfolk, 2/2
//!
//! When this creature enters, exile all artifact and enchantment cards from all graveyards.
//! When this creature leaves the battlefield, return all artifact and enchantment cards from all
//! graveyards to their owners' hands.
// End of the generated card header.
// Provisional (unread 8459f1bb3778, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaprazzanBailiff
    .abilities(&[
        when_enters(&exile(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        })),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_hand(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        })),
    ])
    .card();
