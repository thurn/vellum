// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Incubator {6}
//! Artifact
//!
//! {6}, {T}, Sacrifice this artifact: Search your library for any number of artifact cards, exile
//! them, then create that many 1/1 colorless Myr artifact creature tokens. Then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MYR: CardDef = Token::MyrToken.card();

pub static CARD: CardDef = Printed::MyrIncubator
    .abilities(&[
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &sequence(&[
                Effect::Search {
                    player: Players::You,
                    filter: Filter::Types(Types::ARTIFACT),
                    count: Amount::Fixed(u8::MAX),
                    found: Found::Exile,
                },
                create_tokens_arriving(you(), &MYR, Amount::ThatMany, Arrival::NONE),
            ]),
        ),
    ])
    .card()
    .creating(&[&MYR]);
