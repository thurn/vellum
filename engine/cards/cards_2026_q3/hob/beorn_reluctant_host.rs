// Generated from the card store by `just card header`: notes go below the end marker.
//! Beorn, Reluctant Host {4}{G}
//! Legendary Creature — Human Bear Shapeshifter, 5/5
//!
//! Trample
//!
//! Till and Tend {1}{G}
//! Sorcery — Adventure
//!
//! You may play an additional land this turn. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Provisional (unread 4347381b7b75, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BeornReluctantHost,
    PrintedShape::BeornReluctantHost,
    &[
        Printed::BeornReluctantHost.keywords(Keywords::TRAMPLE),
        Printed::TillAndTend.abilities(&[Ability::spell().effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::ExtraLandPlays(1),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))]),
    ],
);
