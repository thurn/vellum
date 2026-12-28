// Generated from the card store by `just card header`: notes go below the end marker.
//! Hide {R}{W}
//! Instant
//!
//! Put target artifact or enchantment on the bottom of its owner's library.
//!
//! Seek {W}{B}
//! Instant
//!
//! Search target opponent's library for a card and exile it. You gain life equal to its mana value.
//! Then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SEEK: Effect = Effect::SearchZones {
    searcher: Players::You,
    owner: &target_player(),
    zones: &[Zone::Library],
    filter: Filter::Any,
    count: Amount::Fixed(1),
    found: Found::Exile,
    either: false,
};

pub static CARD: CardDef = card_with_shape(
    Card::HideSeek,
    PrintedShape::Hide,
    &[
        Printed::Hide.abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(Filter::Types(
                Types::ARTIFACT.union(Types::ENCHANTMENT),
            )))
            .effect(&put_into_library(target(), LibraryPosition::Bottom))]),
        Printed::Seek.abilities(&[Ability::spell().target(&TargetSpec::opponent()).effect(
            &sequence(&[
                SEEK,
                Effect::GainLife {
                    player: you(),
                    amount: Amount::ManaValue(those()),
                },
            ]),
        )]),
    ],
);
