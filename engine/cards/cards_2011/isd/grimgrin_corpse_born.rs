// Generated from the card store by `just card header`: notes go below the end marker.
//! Grimgrin, Corpse-Born {3}{U}{B}
//! Legendary Creature — Zombie Warrior, 5/5
//!
//! Grimgrin enters tapped and doesn't untap during your untap step.
//! Sacrifice another creature: Untap Grimgrin and put a +1/+1 counter on it.
//! Whenever Grimgrin attacks, destroy target creature defending player controls, then put a +1/+1
//! counter on Grimgrin.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimgrinCorpseBorn
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .effect(&sequence(&[
            Effect::Untap(this()),
            add_counters(this(), CounterKind::PlusOne, 1),
        ])),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&sequence(&[
                destroy(target()),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
    ])
    .wordings(&[
        Wording::of(2)
            .joined(&[Join::And])
            .refers(&[(1, Reference::It)]),
        Wording::of(3)
            .joined(&[Join::Then])
            .refers(&[(1, Reference::Name)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
