// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Machinations {2}{B}
//! Sorcery
//!
//! Look at the top three cards of target player's library. Exile any number of those cards, then
//! put the rest back in any order.
//! Transmute {1}{B}{B} ({1}{B}{B}, Discard this card: Search your library for a card with the same
//! mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a
//! sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimirMachinations
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&Effect::Dig {
                player: you(),
                library: Some(&target_player()),
                look: Amount::Fixed(3),
                take: Taken::Choose(&Choose {
                    filter: Filter::Any,
                    count: u8::MAX,
                    up_to: true,
                    to: PutTo::Exile,
                    different: None,
                }),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Top,
            }),
        Ability::transmute(mana("{1}{B}{B}")),
    ])
    .card();
