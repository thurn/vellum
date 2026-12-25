// Generated from the card store by `just card header`: notes go below the end marker.
//! Cerulean Drake {1}{U}
//! Creature — Drake, 1/1
//!
//! Flying
//! Protection from red (This creature can't be blocked, targeted, dealt damage, enchanted, or
//! equipped by anything red.)
//! Sacrifice this creature: Counter target spell that targets you.
// End of the generated card header.
// Provisional (unread 800bd65a3b03, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CeruleanDrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Targets {
                    what: &Recipients::Players(Players::You),
                    only: false,
                },
            ))
            .effect(&counter(target())),
    ])
    .card();
