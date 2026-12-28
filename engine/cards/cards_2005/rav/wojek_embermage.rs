// Generated from the card store by `just card header`: notes go below the end marker.
//! Wojek Embermage {3}{R}
//! Creature — Human Wizard, 1/2
//!
//! Radiance — {T}: This creature deals 1 damage to target creature and each other creature that
//! shares a color with it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RADIANCE: Objects = Objects::And(
    &target(),
    &permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::SharesColorWithObjects(&target()),
    ])),
);

pub static CARD: CardDef = Printed::WojekEmbermage
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(RADIANCE),
            amount: Amount::Fixed(1),
        })])
    .flavor_words(&[FlavorWord::new(0, "Radiance")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
