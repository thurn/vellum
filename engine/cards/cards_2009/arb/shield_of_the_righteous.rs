// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield of the Righteous {W}{U}
//! Artifact — Equipment
//!
//! Equipped creature gets +0/+2 and has vigilance.
//! Whenever equipped creature blocks a creature, that creature doesn't untap during its
//! controller's next untap step.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldOfTheRighteous
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(0, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Blocks {
                        what: Some(&Filter::Types(Types::CREATURE)),
                    },
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&skip_next_untap(Objects::TriggeredOn)),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
