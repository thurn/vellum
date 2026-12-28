// Generated from the card store by `just card header`: notes go below the end marker.
//! That Which Was Taken {5}
//! Legendary Artifact
//!
//! {4}, {T}: Put a divinity counter on target permanent other than That Which Was Taken.
//! Each permanent with a divinity counter on it has indestructible.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThatWhichWasTaken
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
            .effect(&add_counters(target(), CounterKind::Divinity, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(with_counter(CounterKind::Divinity)),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
