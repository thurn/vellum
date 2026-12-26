// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestral Katana {1}{W}
//! Artifact — Equipment
//!
//! Whenever a Samurai or Warrior you control attacks alone, you may pay {1}. When you do, attach
//! this Equipment to it.
//! Equipped creature gets +2/+1.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const ALONE: Trigger = Trigger::attacks_alone(
    Subject::A(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Samurai),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Subtype(Subtype::Warrior),
            Filter::Whose(&Players::You),
        ]),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::AncestralKatana
    .abilities(&[
        Ability::triggered(&ALONE).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            reflexive_carrying_objects(Condition::Did, 1, &Objects::TriggeredOn),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&attach(this(), Objects::Carried)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
