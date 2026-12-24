// Generated from the card store by `just card header`: notes go below the end marker.
//! Echo of Eons {4}{U}{U}
//! Sorcery
//!
//! Each player shuffles their hand and graveyard into their library, then draws seven cards.
//! Flashback {2}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 7a1c22f534db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoOfEons
    .abilities(&[Ability::spell().effect(&sequence(&[
        shuffle_into(
            each_player(),
            Objects::CardsIn {
                players: &each_player(),
                zones: &[Zone::Hand, Zone::Graveyard],
            },
        ),
        draw(each_player(), 7),
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{U}"),
        parts: &[],
    }])
    .card();
