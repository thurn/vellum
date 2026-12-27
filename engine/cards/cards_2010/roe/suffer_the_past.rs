// Generated from the card store by `just card header`: notes go below the end marker.
//! Suffer the Past {X}{B}
//! Instant
//!
//! Exile X target cards from target player's graveyard. For each card exiled this way, that player
//! loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SufferThePast
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::exactly_x(TargetKind::GraveyardCard, Filter::Any).owned_by_target(0),
        ])
        .effect(&sequence(&[
            exile(nth_target(1)),
            Effect::LoseLife {
                player: target_player(),
                amount: Amount::Count(&Objects::ExiledThisWay),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&Objects::ExiledThisWay),
            },
        ]))])
    .card();
