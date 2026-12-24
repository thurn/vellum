// Generated from the card store by `just card header`: notes go below the end marker.
//! Boommobile {2}{R}{R}
//! Artifact — Vehicle, 5/5
//!
//! When this Vehicle enters, add four mana of any one color. Spend this mana only to activate
//! abilities.
//! Exhaust — {X}{2}{R}: This Vehicle deals X damage to any target. Put a +1/+1 counter on this
//! Vehicle. (Activate each exhaust ability only once.)
//! Crew 2
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use vellum_card::SpecIx;

use crate::prelude::*;

/// "Spend this mana only to activate abilities."
static ABILITIES: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOfSources(&Filter::Any),
    rider: None,
};

pub static CARD: CardDef = Printed::Boommobile
    .abilities(&[
        when_enters(&add_restricted_mana_of_one_color(
            you(),
            Amount::Fixed(4),
            &ABILITIES,
        )),
        Ability::activated(Cost::mana(mana("{X}{2}{R}")))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::X,
                },
                add_counters(this(), CounterKind::PlusOne, 1),
            ]))
            .exhaust(),
        Ability::crew(2),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
