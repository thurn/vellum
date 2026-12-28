// Generated from the card store by `just card header`: notes go below the end marker.
//! Raft Security Officer {1}{W}
//! Creature — Human Soldier, 1/3
//!
//! {2}, {T}: Tap target creature. This ability costs {1} less to activate if it targets a creature
//! with power 3 or less.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SMALL: Filter = Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(3)]);

pub static CARD: CardDef = Printed::RaftSecurityOfficer
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))
            .costs_less_if_targets(1, &SMALL)],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RAFT: &str = Card::RaftSecurityOfficer;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const WURM: &str = Card::CrawWurm;

    pub const SCENARIOS: &[Scenario] = &[
        // One Plains pays for tapping a creature with power 2.
        Scenario::new("Raft Security Officer taps a small creature for one mana")
            .battlefield(P0, &[RAFT, Card::Plains])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.activates(RAFT, 0),
                ME.targets(BEARS),
                Resolve,
                THEM.tapped(BEARS, 1),
                ME.tapped(Card::Plains, 1),
            ]),
        // A creature with power 6 takes the full {2}.
        Scenario::new("Raft Security Officer pays full price for a large creature")
            .battlefield(P0, &[RAFT, Card::Plains, Card::Plains])
            .battlefield(P1, &[WURM, GIANT])
            .actions(&[
                ME.activates(RAFT, 0),
                ME.targets(WURM),
                Resolve,
                THEM.tapped(WURM, 1),
                ME.tapped(Card::Plains, 2),
            ]),
    ];
}
