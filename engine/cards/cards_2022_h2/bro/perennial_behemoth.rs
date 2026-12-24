// Generated from the card store by `just card header`: notes go below the end marker.
//! Perennial Behemoth {5}
//! Artifact Creature — Beast, 2/7
//!
//! You may play lands from your graveyard.
//! Unearth {G}{G} ({G}{G}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Provisional (unread 796991416c99, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerennialBehemoth
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::AsUsual,
        }),
        Ability::unearth(mana("{G}{G}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
