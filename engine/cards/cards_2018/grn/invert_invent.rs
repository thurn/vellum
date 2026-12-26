// Generated from the card store by `just card header`: notes go below the end marker.
//! Invert {U/R}
//! Instant
//!
//! Switch the power and toughness of each of up to two target creatures until end of turn.
//!
//! Invent {4}{U}{R}
//! Instant
//!
//! Search your library for an instant card and/or a sorcery card, reveal them, put them into your
//! hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvertInvent,
    PrintedShape::Invert,
    &[
        Printed::Invert.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[Modification::SwitchPt],
                Duration::EndOfTurn,
            ))]),
        Printed::Invent.abilities(&[Ability::spell().effect(&Effect::Search {
            player: you(),
            filter: Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            count: Amount::Fixed(2),
            found: Found::RevealOneOfEachToHand,
        })]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
