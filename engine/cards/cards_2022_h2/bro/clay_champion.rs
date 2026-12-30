// Generated from the card store by `just card header`: notes go below the end marker.
//! Clay Champion {X}{4}
//! Artifact Creature — Construct, 2/2
//!
//! This creature enters with three +1/+1 counters on it for each {G}{G} spent to cast it.
//! When this creature enters, choose up to two other target creatures you control. For each {W}{W}
//! spent to cast this creature, put a +1/+1 counter on each of them.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClayChampion
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Times(
                3,
                &Amount::DividedBy {
                    of: &Amount::Paid(PaidAmount::ColorSpent(Objects::This, ManaColor::Green)),
                    by: 2,
                },
            ),
        )),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature_you_control()).other())
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::DividedBy {
                    of: &Amount::Paid(PaidAmount::ColorSpent(Objects::This, ManaColor::White)),
                    by: 2,
                },
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHAMPION: &str = Card::ClayChampion;
    const BEARS: &str = Card::GrizzlyBears;
    const LIONS: &str = Card::SavannahLions;

    pub const SCENARIOS: &[Scenario] = &[
        // {X}{4} with X = 0 takes all four lands: one {G}{G} pair and one {W}{W} pair.
        Scenario::new("a green pair gives three counters and a white pair one to each target")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                    BEARS,
                    LIONS,
                ],
            )
            .hand(P0, &[CHAMPION])
            .actions(&[
                ME.casts(CHAMPION),
                Resolve,
                ME.target_count(2),
                ME.targets(BEARS),
                Resolve,
                ME.pt(CHAMPION, 5, 5),
                ME.pt(BEARS, 3, 3),
                ME.pt(LIONS, 3, 2),
            ]),
        Scenario::new("no pair of either color puts no counter anywhere")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Plains,
                    Card::Wastes,
                    Card::Wastes,
                    BEARS,
                ],
            )
            .hand(P0, &[CHAMPION])
            .actions(&[
                ME.casts(CHAMPION),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.pt(CHAMPION, 2, 2),
                ME.pt(BEARS, 2, 2),
            ]),
    ];
}
