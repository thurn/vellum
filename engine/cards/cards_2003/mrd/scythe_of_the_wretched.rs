// Generated from the card store by `just card header`: notes go below the end marker.
//! Scythe of the Wretched {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2.
//! Whenever a creature dealt damage by equipped creature this turn dies, return that card to the
//! battlefield under your control. Attach this Equipment to that creature.
//! Equip {4}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DAMAGED_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DEALT_DAMAGE_BY_HOST,
    ])),
);

pub static CARD: CardDef = Printed::ScytheOfTheWretched
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(&DAMAGED_DIES).effect(&sequence(&[
            put_onto_battlefield(&onto_battlefield_under(
                Objects::TriggeredOnIn(Zone::Graveyard),
                you(),
            )),
            attach(this(), those()),
        ])),
        Ability::equip(mana("{4}")),
    ])
    .card();
