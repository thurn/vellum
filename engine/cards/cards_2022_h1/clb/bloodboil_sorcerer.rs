// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodboil Sorcerer {3}{R}
//! Creature — Human Shaman Sorcerer, 3/3
//!
//! When this creature enters, you take the initiative.
//! Crown of Madness — {1}{R}, Sacrifice an artifact or creature: Goad target creature. (Until your
//! next turn, that creature attacks each combat if able and attacks a player other than you if
//! able.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodboilSorcerer
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{R}"),
        &[CostPart::sacrifice(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))],
    ))
    .target(&TargetSpec::creature())
    .effect(&goad(target()))])
    .flavor_words(&[FlavorWord::new(0, "Crown of Madness")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
