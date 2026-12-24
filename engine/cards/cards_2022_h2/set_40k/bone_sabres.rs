// Generated from the card store by `just card header`: notes go below the end marker.
//! Bone Sabres {2}{G}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, put four +1/+1 counters on it.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 7bbab322eafd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoneSabres
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&add_counters(that_card(), CounterKind::PlusOne, 4)),
        Ability::equip(mana("{3}")),
    ])
    .card();
