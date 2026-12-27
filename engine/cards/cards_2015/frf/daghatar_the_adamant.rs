// Generated from the card store by `just card header`: notes go below the end marker.
//! Daghatar the Adamant {3}{W}
//! Legendary Creature — Human Warrior, 0/0
//!
//! Vigilance
//! Daghatar enters with four +1/+1 counters on it.
//! {1}{B/G}{B/G}: Move a +1/+1 counter from target creature onto a second target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaghatarTheAdamant
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(4),
        )),
        Ability::activated(Cost::mana(mana("{1}{B/G}{B/G}")))
            .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
            .effect(&move_counter(CounterKind::PlusOne, target(), nth_target(1))),
    ])
    .wordings(&[
        Wording::of(0).short_name(),
        Wording::of(1).says_second_target(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DAGHATAR: &str = Card::DaghatarTheAdamant;

    pub const SCENARIOS: &[Scenario] = &[
        // Daghatar is the first target, so only the two other creatures can be the second.
        Scenario::new("Daghatar the Adamant moves a counter onto a second creature")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                    Card::Forest,
                    Card::Swamp,
                    Prop::GreenCreature,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[DAGHATAR])
            .actions(&[
                ME.casts(DAGHATAR),
                Resolve,
                ME.activates(DAGHATAR, 1),
                ME.targets(DAGHATAR),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.counters(DAGHATAR, CounterKind::PlusOne, 3),
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 1),
            ]),
    ];
}
