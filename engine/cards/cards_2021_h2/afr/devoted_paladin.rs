// Generated from the card store by `just card header`: notes go below the end marker.
//! Devoted Paladin {4}{W}
//! Creature — Orc Knight, 4/4
//!
//! Beacon of Hope — When this creature enters, creatures you control get +1/+1 and gain vigilance
//! until end of turn.
// End of the generated card header.
// Provisional (unread d4425bb1da54, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevotedPaladin
    .abilities(&[when_enters(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Beacon of Hope")])
    .card();
