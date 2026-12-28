// Generated from the card store by `just card header`: notes go below the end marker.
//! Festival of the Guildpact {X}{W}
//! Instant
//!
//! Prevent the next X damage that would be dealt to you this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FestivalOfTheGuildpact
    .abilities(&[Ability::spell().effect(&sequence(&[
        prevent_damage(
            Recipients::Players(you()),
            Prevention::NextAmount(&Amount::X),
            None,
            PreventSide::To,
            false,
        ),
        draw(you(), 1),
    ]))])
    .card();
