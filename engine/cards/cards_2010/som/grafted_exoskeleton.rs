// Generated from the card store by `just card header`: notes go below the end marker.
//! Grafted Exoskeleton {4}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has infect. (It deals damage to creatures in the form of -1/-1
//! counters and to players in the form of poison counters.)
//! Whenever this Equipment becomes unattached from a permanent, sacrifice that permanent.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraftedExoskeleton
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::INFECT),
            ],
        }),
        // "That permanent" only if you still control it (CR 701.21a: a player can't sacrifice a
        // permanent they don't control).
        Ability::triggered(&Trigger::becomes_unattached(vellum_card::Subject::This)).effect(
            &if_then(
                Condition::Is(Objects::TriggeredOn, yours()),
                &sacrifice(Objects::TriggeredOn),
            ),
        ),
        Ability::equip(mana("{2}")),
    ])
    .card();
