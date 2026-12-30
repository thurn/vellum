// Generated from the card store by `just card header`: notes go below the end marker.
//! Strax, Sontaran Nurse {3}{R}{G}
//! Legendary Creature — Alien Cleric, 5/5
//!
//! Vigilance, trample
//! Grenades! — {2}, {T}, Sacrifice an artifact: Choose a player at random. When you do, Strax
//! fights another target creature that player controls.
//! Glory of Battle — Whenever Strax deals damage to a creature, put a +1/+1 counter on Strax.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::StraxSontaranNurse
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
            ],
        ))
        .effect(&sequence(&[
            Effect::Choice(ChoiceEffect::PlayerAtRandom),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(
                &TargetSpec::permanent(Filter::Types(Types::CREATURE))
                    .other()
                    .that_player_controls(),
            )
            .effect(&fight(this(), target())),
        Ability::triggered(&Trigger::deals_damage(
            Subject::This,
            Dealing::Any,
            DealtTo::Permanent(&creature()),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(0, Reference::Name)]),
        Wording::of(2).refers(&[(1, Reference::Name)]),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Grenades!"),
        FlavorWord::new(2, "Glory of Battle"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
