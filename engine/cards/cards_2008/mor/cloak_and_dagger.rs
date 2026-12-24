// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloak and Dagger {2}
//! Kindred Artifact — Rogue Equipment
//!
//! Equipped creature gets +2/+0 and has shroud. (It can't be the target of spells or abilities.)
//! Whenever a Rogue creature enters, you may attach this Equipment to it.
//! Equip {3}
// End of the generated card header.
// Provisional (unread 74cb0193b253, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Subtype(Subtype::Rogue),
    ])),
);

pub static CARD: CardDef = Printed::CloakAndDagger
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::SHROUD),
            ],
        }),
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &attach(this(), that_card()))),
        Ability::equip(mana("{3}")),
    ])
    .card();
