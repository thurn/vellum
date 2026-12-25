// Generated from the card store by `just card header`: notes go below the end marker.
//! Terashi's Grasp {2}{W}
//! Sorcery — Arcane
//!
//! Destroy target artifact or enchantment. You gain life equal to its mana value.
// End of the generated card header.
// Provisional (unread 31eae63db23b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerashisGrasp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::ManaValue(target()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
