// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret's Ambition {3}{U}{U}
//! Sorcery
//!
//! Draw three cards. If you control no artifacts, discard a card.
// End of the generated card header.
// Provisional (unread 45681657312c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TezzeretsAmbition
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ),
            &discard(you(), 1),
        ),
    ]))])
    .card();
