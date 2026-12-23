// Generated from the card store by `just card header`: notes go below the end marker.
//! Elixir {1}
//! Artifact
//!
//! This artifact enters tapped.
//! {5}, {T}, Exile this artifact: Shuffle all nonland cards from your graveyard into your library.
//! You gain life equal to the number of cards shuffled into your library this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Elixir
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::EXILE])).effect(
            &sequence(&[
                shuffle_into(you(), cards_in(Zone::Graveyard, &you(), nonland())),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::ThatMany,
                },
            ]),
        ),
    ])
    .card();
