// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret's Ambition {3}{U}{U}
//! Sorcery
//!
//! Draw three cards. If you control no artifacts, discard a card.
// End of the generated card header.
// Phase draft 96502437b6b0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TezzeretsAmbition
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ),
            &discard(you(), 1),
        ),
    ]))])
    .card();
