// Generated from the card store by `just card header`: notes go below the end marker.
//! V.A.T.S. {2}{B}{B}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Choose any number of target creatures with equal toughness. Destroy the chosen creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VATS
    .abilities(&[
        Ability::split_second(),
        Ability::spell()
            .target(
                &TargetSpec::creature()
                    .range(0, u8::MAX)
                    .same_value(Stat::Toughness),
            )
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VATS: &str = Card::VATS;
    const BEARS: &str = Card::GrizzlyBears;
    const SWIFTSPEAR: &str = Card::MonasterySwiftspear;
    const LIONS: &str = Card::SavannahLions;
    const LANDS: &[&str] = &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("V.A.T.S. destroys creatures with equal toughness")
            .battlefield(P0, LANDS)
            .battlefield(P1, &[BEARS, SWIFTSPEAR, LIONS])
            .hand(P0, &[VATS])
            .interaction(&[SWIFTSPEAR, LIONS])
            .actions(&[
                ME.casts(VATS),
                ME.deciding(DecisionKind::TargetCount, 3),
                ME.target_count(2),
                ME.targets(BEARS),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                THEM.has(Zone::Graveyard, SWIFTSPEAR, 1),
                THEM.controls(LIONS, 1),
            ]),
        Scenario::new("V.A.T.S. does nothing once its targets' toughness differs")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    SWIFTSPEAR,
                ],
            )
            .battlefield(P1, &[BEARS])
            .hand(P0, &[VATS])
            .interaction(&[SWIFTSPEAR])
            .actions(&[
                ME.casts(VATS),
                ME.target_count(2),
                ME.targets(SWIFTSPEAR),
                Resolve,
                Resolve,
                ME.controls(SWIFTSPEAR, 1),
                THEM.controls(BEARS, 1),
            ]),
    ];
}
