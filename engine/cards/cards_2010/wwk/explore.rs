// Generated from the card store by `just card header`: notes go below the end marker.
//! Explore {1}{G}
//! Sorcery
//!
//! You may play an additional land this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 1dc71e6d0f2a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Explore
    .abilities(&[Ability::spell().effect(&sequence(&[
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::ExtraLandPlays(1),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();
