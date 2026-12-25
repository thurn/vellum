// Generated from the card store by `just card header`: notes go below the end marker.
//! Wanda's Vision {3}{R}{R}
//! Enchantment
//!
//! Whenever you cast your second spell each turn, exile cards from the top of your library until
//! you exile a nonland card. You may cast that card without paying its mana cost.
// End of the generated card header.
// Provisional (unread cec77e3ef9ba, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WandasVision
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&Effect::ExileUntil {
        player: you(),
        matching: ExileMatch::Card {
            filter: Filter::Not(&Filter::Types(Types::LAND)),
            below: None,
        },
        when_found: &may_cast_free(you(), those()),
    })])
    .card();
