// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Carver {B}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control.
//! Equipped creature gets +1/+0. It gets +3/+1 instead as long as an opponent has eight or more
//! cards in their graveyard.
//! Equip {2}{B}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EIGHT_CARDS: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::Count(&graveyard_of(&Players::You)),
    ),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = Printed::MindCarver
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Not(&EIGHT_CARDS)),
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(EIGHT_CARDS),
            modifications: &[Modification::ModifyPt(3, 1)],
        })
        .in_paragraph_before(),
        Ability::equip(mana("{2}{B}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
