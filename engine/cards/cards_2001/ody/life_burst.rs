// Generated from the card store by `just card header`: notes go below the end marker.
//! Life Burst {1}{W}
//! Instant
//!
//! Target player gains 4 life, then gains 4 life for each card named Life Burst in each graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LifeBurst
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            gain_life(target_player(), 4),
            Effect::GainLife {
                player: target_player(),
                amount: Amount::Times(
                    4,
                    &Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::EachPlayer,
                        Filter::Named("Life Burst"),
                    )),
                ),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
