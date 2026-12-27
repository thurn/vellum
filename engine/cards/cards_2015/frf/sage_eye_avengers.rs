// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage-Eye Avengers {4}{U}{U}
//! Creature — Djinn Monk, 4/5
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever this creature attacks, you may return target creature to its owner's hand if its power
//! is less than this creature's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SageEyeAvengers
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::creature())
            // The powers are compared only as the ability resolves, so any creature is a legal
            // target.
            .effect(&if_then(
                Condition::Compare(
                    Amount::Power(target()),
                    Comparison::LessThan,
                    Amount::Power(this()),
                ),
                &may(you(), &return_to_hand(target())),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::Name),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AVENGERS: &str = Card::SageEyeAvengers;
    const BEARS: &str = Card::GrizzlyBears;
    const ELEMENTAL: &str = Card::AirElemental;
    const GROWTH: &str = Card::GiantGrowth;
    const MURDER: &str = Card::Murder;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Sage-Eye Avengers returns a creature with less power")
            .battlefield(P0, &[AVENGERS])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.attacks_with(AVENGERS),
                ME.targets(BEARS),
                Resolve,
                ME.yes(),
                THEM.controls(BEARS, 0),
                THEM.has(Zone::Hand, BEARS, 1),
            ]),
        Scenario::new("Sage-Eye Avengers leaves a creature with equal power")
            .battlefield(P0, &[AVENGERS])
            .battlefield(P1, &[ELEMENTAL])
            .actions(&[
                ME.attacks_with(AVENGERS),
                ME.targets(ELEMENTAL),
                Resolve,
                THEM.controls(ELEMENTAL, 1),
            ]),
        // Giant Growth and prowess make the Avengers 8/9, and the trigger reads that power
        // from the creature as it last existed once Murder has destroyed it.
        Scenario::new("Sage-Eye Avengers compares its last known power after it dies")
            .battlefield(P0, &[AVENGERS, Card::Forest])
            .battlefield(P1, &[ELEMENTAL, Card::Swamp, Card::Swamp, Card::Swamp])
            .interaction(&[GROWTH, MURDER])
            .hand(P0, &[GROWTH])
            .hand(P1, &[MURDER])
            .actions(&[
                ME.passes(),
                THEM.passes(),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(AVENGERS),
                ME.targets(ELEMENTAL),
                ME.casts(GROWTH),
                ME.targets(AVENGERS),
                Resolve,
                Resolve,
                ME.pt(AVENGERS, 8, 9),
                ME.passes(),
                THEM.casts(MURDER),
                THEM.targets(AVENGERS),
                Resolve,
                ME.controls(AVENGERS, 0),
                Resolve,
                ME.yes(),
                THEM.controls(ELEMENTAL, 0),
            ]),
    ];
}
