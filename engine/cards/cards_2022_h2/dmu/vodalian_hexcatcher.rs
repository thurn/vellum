// Generated from the card store by `just card header`: notes go below the end marker.
//! Vodalian Hexcatcher {1}{U}
//! Creature — Merfolk Wizard, 1/1
//!
//! Flash
//! Other Merfolk you control get +1/+1.
//! Sacrifice a Merfolk: Counter target noncreature spell unless its controller pays {1}.
// End of the generated card header.
// Provisional (unread e17570a3b794, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VodalianHexcatcher
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Merfolk),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Merfolk,
        ))]))
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&unless_its_controller_pays(&counter(target()), mana("{1}"))),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
