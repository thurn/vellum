// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost, Spectral Saboteur {2}{U/B}
//! Legendary Creature — Human Rogue Villain, 2/2
//!
//! Flash
//! Intangibility — Ghost can't be blocked.
// End of the generated card header.
// Provisional (unread 8f808e903df3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostSpectralSaboteur
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .flavor_words(&[FlavorWord::new(0, "Intangibility")])
    .card();
