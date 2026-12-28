// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Conditioning {6}{B}
//! Sorcery
//!
//! Any number of target players each discard a number of cards equal to the greatest mana value
//! among permanents you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabalConditioning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(u8::MAX, TargetKind::Player, Filter::Any))
        .effect(&Effect::Discard {
            player: target_player(),
            count: Amount::Greatest(Stat::ManaValue, &permanents(Filter::Whose(&Players::You))),
        })])
    .card();
