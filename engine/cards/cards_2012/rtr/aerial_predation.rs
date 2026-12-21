// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerial Predation {2}{G}
//! Instant
//!
//! Destroy target creature with flying. You gain 2 life.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerialPredation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 2)]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PREDATION: &str = Card::AerialPredation;

    pub const SCENARIOS: &[Scenario] = &[
        // Aerial Predation cannot be cast without a creature with flying to target.
        Scenario::new("Aerial Predation cannot be cast without a creature with flying")
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[PREDATION, Card::Forest])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
        // If the targeted creature with flying leaves before resolution, Aerial Predation does not
        // resolve and its controller does not gain 2 life.
        Scenario::new("Aerial Predation grants no life if its target leaves before resolution")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[PREDATION, Prop::Removal])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.casts(PREDATION),
                ME.casts(Prop::Removal),
                Resolve,
                Resolve,
                ME.life(20),
                ME.has(Zone::Graveyard, PREDATION, 1),
            ]),
    ];
}
