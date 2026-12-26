// Generated from the card store by `just card header`: notes go below the end marker.
//! Team Pennant {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has vigilance and trample.
//! Equip creature token {1}
//! Equip {3}
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_TOKEN: [TargetSpec; 1] = [TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Token,
    ]),
)];

pub static CARD: CardDef = Printed::TeamPennant
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::TRAMPLE)),
            ],
        }),
        Ability::equip_quality(&CREATURE_TOKEN, mana("{1}")),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PENNANT: &str = Card::TeamPennant;
    const BEAR: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a creature that is no token can't be equipped for {1}")
            .battlefield(P0, &[PENNANT, BEAR, Card::Plains])
            .actions(&[
                advance_to(1, TurnStep::PrecombatMain),
                ME.can_activate(PENNANT, false),
            ]),
        Scenario::new("equip {3} takes any creature you control")
            .battlefield(
                P0,
                &[PENNANT, BEAR, Card::Plains, Card::Plains, Card::Plains],
            )
            .actions(&[ME.activates(PENNANT, 2), Resolve, ME.pt(BEAR, 3, 3)]),
    ];
}
