// Generated from the card store by `just card header`: notes go below the end marker.
//! Inventor's Goggles {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+2.
//! Whenever an Artificer you control enters, you may attach this Equipment to it.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread c61ced1b4e78, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Artificer),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::InventorsGoggles
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &attach(this(), that_card()))),
        Ability::equip(mana("{2}")),
    ])
    .card();
