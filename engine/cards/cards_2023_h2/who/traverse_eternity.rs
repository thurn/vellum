// Generated from the card store by `just card header`: notes go below the end marker.
//! Traverse Eternity {2}{U}{U}
//! Sorcery
//!
//! Draw cards equal to the greatest mana value among historic permanents you control. (Artifacts,
//! legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread 14673dda68a2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraverseEternity
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Greatest(
            Stat::ManaValue,
            &permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Historic,
            ])),
        ),
    })])
    .card();
