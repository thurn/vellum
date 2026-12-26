// Generated from the card store by `just card header`: notes go below the end marker.
//! Righteous Valkyrie {2}{W}
//! Creature — Angel Cleric, 2/4
//!
//! Flying
//! Whenever another Angel or Cleric you control enters, you gain life equal to that creature's
//! toughness.
//! As long as you have at least 7 life more than your starting life total, creatures you control
//! get +2/+2.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ANGEL_OR_CLERIC: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Angel),
        Filter::Subtype(Subtype::Cleric),
    ]),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::RighteousValkyrie
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::Another(ANGEL_OR_CLERIC),
        ))
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Toughness(Objects::TriggeredOn),
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: Some(Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtLeast,
                Amount::Plus(7, &Amount::StartingLife(Players::You)),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
