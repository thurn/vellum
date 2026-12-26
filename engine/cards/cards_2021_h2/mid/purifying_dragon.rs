// Generated from the card store by `just card header`: notes go below the end marker.
//! Purifying Dragon {3}{R}{R}
//! Creature — Dragon, 4/3
//!
//! Flying
//! Whenever this creature attacks, it deals 1 damage to target creature defending player controls.
//! If that creature is a Zombie, this creature deals 2 damage to it instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
const ZOMBIE: Condition = Condition::Is(
    Objects::Target(SpecIx::new(0)),
    Filter::Subtype(Subtype::Zombie),
);
pub static CARD: CardDef = Printed::PurifyingDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::If {
                condition: &ZOMBIE,
                then: &Amount::Fixed(2),
                otherwise: &Amount::Fixed(1),
            },
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
