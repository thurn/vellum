// Generated from the card store by `just card header`: notes go below the end marker.
//! Hot Soup {1}
//! Artifact — Equipment
//!
//! Equipped creature can't be blocked.
//! Whenever equipped creature is dealt damage, destroy it.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 3a6bdf87739e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HotSoup
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::is_dealt_damage(
            vellum_card::Subject::AttachedTo,
            false,
        ))
        .effect(&destroy(that_card())),
        Ability::equip(mana("{3}")),
    ])
    .card();
