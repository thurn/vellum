// Generated from the card store by `just card header`: notes go below the end marker.
//! Urban Evolution {3}{G}{U}
//! Sorcery
//!
//! Draw three cards. You may play an additional land this turn.
// End of the generated card header.
// Provisional (unread 2334944c9d31, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrbanEvolution
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::ExtraLandPlays(1),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
