// Generated from the card store by `just card header`: notes go below the end marker.
//! Obsidian Battle-Axe {3}
//! Kindred Artifact — Warrior Equipment
//!
//! Equipped creature gets +2/+1 and has haste.
//! Whenever a Warrior creature enters, you may attach this Equipment to it.
//! Equip {3}
// End of the generated card header.
// Provisional (unread 2114f98936c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Subtype(Subtype::Warrior),
    ])),
);

pub static CARD: CardDef = Printed::ObsidianBattleAxe
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 1),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &attach(this(), that_card()))),
        Ability::equip(mana("{3}")),
    ])
    .card();
