// Generated from the card store by `just card header`: notes go below the end marker.
//! Whispersilk Cloak {3}
//! Artifact — Equipment
//!
//! Equipped creature can't be blocked and has shroud. (It can't be the target of spells or
//! abilities.)
//! Equip {2}
// End of the generated card header.
// Provisional (unread a8ed5e8923c7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhispersilkCloak
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        })
        .in_paragraph_before(),
        Ability::equip(mana("{2}")),
    ])
    .card();
