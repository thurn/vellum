// Generated from the card store by `just card header`: notes go below the end marker.
//! Freewind Equenaut {2}{W}
//! Creature — Human Archer, 2/2
//!
//! Flying
//! As long as this creature is enchanted, it has "{T}: This creature deals 2 damage to target
//! attacking or blocking creature."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreewindEquenaut
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(
            Objects::This,
            Filter::Enchanted { ours: false },
        )),
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
