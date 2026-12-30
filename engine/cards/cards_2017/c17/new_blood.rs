// Generated from the card store by `just card header`: notes go below the end marker.
//! New Blood {2}{B}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, tap an untapped Vampire you control.
//! Gain control of target creature. Change the text of that creature by replacing all instances of
//! one creature type with Vampire.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SubtypeWord;

pub static CARD: CardDef = Printed::NewBlood
    .additional_cost(&[CostPart::tap_n(
        Filter::All(&[Filter::Subtype(Subtype::Vampire), yours()]),
        1,
    )])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::Indefinite),
            change_text(
                target(),
                TextWords::CreatureTypesTo(SubtypeWord::new(Subtype::Vampire)),
                Duration::Indefinite,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
