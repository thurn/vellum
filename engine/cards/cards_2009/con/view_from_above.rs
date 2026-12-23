// Generated from the card store by `just card header`: notes go below the end marker.
//! View from Above {1}{U}
//! Instant
//!
//! Target creature gains flying until end of turn. If you control a white permanent, return View
//! from Above to its owner's hand.
// End of the generated card header.
// Phase draft c520c4aea61d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViewFromAbove
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Colors(Colors::WHITE),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &return_to_hand(this()),
            ),
        ]))])
    .card();
