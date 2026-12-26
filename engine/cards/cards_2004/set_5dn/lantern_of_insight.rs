// Generated from the card store by `just card header`: notes go below the end marker.
//! Lantern of Insight {1}
//! Artifact
//!
//! Players play with the top card of their libraries revealed.
//! {T}, Sacrifice this artifact: Target player shuffles.
// End of the generated card header.
// Provisional (unread 44fcda1395a4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LanternOfInsight
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
            when: When::AsUsual,
        }),
        Ability::activated(tap_and_sacrifice())
            .target(&TargetSpec::player())
            .effect(&shuffle(target_player())),
    ])
    .card();
