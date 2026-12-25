// Generated from the card store by `just card header`: notes go below the end marker.
//! Marina Vendrell {W}{U}{B}{R}{G}
//! Legendary Creature — Human Warlock, 3/5
//!
//! When Marina Vendrell enters, reveal the top seven cards of your library. Put all enchantment
//! cards from among them into your hand and the rest on the bottom of your library in a random
//! order.
//! {T}: Lock or unlock a door of target Room you control. Activate only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENCHANTMENT: Filter = Filter::Types(Types::ENCHANTMENT);

/// The seven cards revealed.
const THEM: Objects = Objects::RevealedBy(&Players::You);

pub static CARD: CardDef = Printed::MarinaVendrell
    .abilities(&[
        when_enters(&sequence(&[
            reveal(top_of_library(&Players::You, 7)),
            return_to_hand(matching(&THEM, ENCHANTMENT)),
            put_into_library(
                matching(&THEM, Filter::Not(&ENCHANTMENT)),
                LibraryPosition::BottomRandom,
            ),
        ])),
        Ability::activated(Cost::TAP)
            .effect(&lock_or_unlock_a_door(target()))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Room), yours()]),
            ))
            .as_a_sorcery(),
    ])
    .card();
