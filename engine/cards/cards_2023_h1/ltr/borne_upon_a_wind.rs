// Generated from the card store by `just card header`: notes go below the end marker.
//! Borne Upon a Wind {1}{U}
//! Instant
//!
//! You may cast spells this turn as though they had flash.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 19f2266d42c0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorneUponAWind
    .abilities(&[Ability::spell().effect(&sequence(&[
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::CastSpells(Filter::Any),
                when: When::AsInstant,
            },
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();
