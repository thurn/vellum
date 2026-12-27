// Generated from the card store by `just card header`: notes go below the end marker.
//! Reach of Shadows {4}{B}
//! Instant
//!
//! Destroy target creature that's one or more colors.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReachOfShadows
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colored]),
        ))
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REACH: &str = Card::ReachOfShadows;

    pub const SCENARIOS: &[Scenario] = &[
        // Ornithopter is colorless, so only the two colored creatures can be targeted.
        Scenario::new("Reach of Shadows can't target a colorless creature")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(
                P1,
                &[Prop::ColorlessCreature, Prop::GreenCreature, Prop::Vanilla],
            )
            .hand(P0, &[REACH])
            .actions(&[
                ME.casts(REACH),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(Prop::GreenCreature),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.controls(Prop::ColorlessCreature, 1),
            ]),
    ];
}
