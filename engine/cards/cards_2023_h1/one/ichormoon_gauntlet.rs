// Generated from the card store by `just card header`: notes go below the end marker.
//! Ichormoon Gauntlet {2}{U}
//! Artifact
//!
//! Planeswalkers you control have "[0]: Proliferate" and "[−12]: Take an extra turn after this
//! one."
//! Whenever you cast a noncreature spell, choose a counter on target permanent. Put an additional
//! counter of that kind on that permanent.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IchormoonGauntlet
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0), Modification::grant(1)],
        }),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&add_counter_of_a_kind_on(target())),
    ])
    .grants(&[
        Ability::activated(Cost::loyalty(0)).effect(&Effect::Proliferate),
        Ability::activated(Cost::loyalty(-12)).effect(&extra_turn(you())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
