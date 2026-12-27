// Generated from the card store by `just card header`: notes go below the end marker.
//! Cautery Sliver {R}{W}
//! Creature — Sliver, 2/2
//!
//! All Slivers have "{1}, Sacrifice this permanent: This permanent deals 1 damage to any target."
//! All Slivers have "{1}, Sacrifice this permanent: Prevent the next 1 damage that would be dealt
//! to target player, planeswalker, or Sliver creature this turn."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CauterySliver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Subtype(Subtype::Sliver)),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Subtype(Subtype::Sliver)),
            condition: None,
            modifications: &[Modification::grant(1)],
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .grants(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::AnyOf(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::All(&[Filter::Subtype(Subtype::Sliver), creature()]),
                ]),
            ))
            .effect(&prevent_next_damage_to_any_target(1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
