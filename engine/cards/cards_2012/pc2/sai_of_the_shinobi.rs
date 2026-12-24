// Generated from the card store by `just card header`: notes go below the end marker.
//! Sai of the Shinobi {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! Whenever a creature you control enters, you may attach this Equipment to it.
//! Equip {2}
// End of the generated card header.
// Provisional (unread da0aa5b9b9ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SaiOfTheShinobi
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &attach(this(), that_card()))),
        Ability::equip(mana("{2}")),
    ])
    .card();
