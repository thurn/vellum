// Generated from the card store by `just card header`: notes go below the end marker.
//! Unbury {1}{B}
//! Instant
//!
//! Choose one —
//! • Return target creature card from your graveyard to your hand.
//! • Return two target creature cards that share a creature type from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Unbury
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
            ]))],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::exactly(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), yours()]),
            )
            .sharing_creature_type()],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const UNBURY: &str = Card::Unbury;
    const PIKER: &str = Card::GoblinPiker;
    const RAIDER: &str = Card::RagingGoblin;
    const BEARS: &str = Card::GrizzlyBears;
    const OOZE: &str = Card::ScavengingOoze;
    const LANDS: &[&str] = &[Card::Swamp, Card::Swamp];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("one creature card returns to hand")
            .hand(P0, &[UNBURY])
            .battlefield(P0, LANDS)
            .graveyard(P0, &[BEARS])
            .actions(&[ME.casts(UNBURY), Resolve, ME.has(Zone::Hand, BEARS, 1)]),
        Scenario::new("two Goblin cards share a creature type and both return")
            .interaction(&[PIKER, RAIDER])
            .hand(P0, &[UNBURY])
            .battlefield(P0, LANDS)
            .graveyard(P0, &[PIKER, RAIDER, BEARS])
            .actions(&[
                ME.casts(UNBURY),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.targets(PIKER),
                Resolve,
                ME.has(Zone::Hand, PIKER, 1),
                ME.has(Zone::Hand, RAIDER, 1),
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
        Scenario::new("one of the two leaves the graveyard and the other still returns")
            .interaction(&[PIKER, RAIDER, OOZE])
            .hand(P0, &[UNBURY])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[OOZE, Card::Forest])
            .graveyard(P0, &[PIKER, RAIDER])
            .actions(&[
                ME.casts(UNBURY),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.targets(PIKER),
                THEM.activates(OOZE, 0),
                THEM.targets(PIKER),
                Resolve,
                ME.has(Zone::Hand, RAIDER, 1),
                ME.has(Zone::Exile, PIKER, 1),
            ]),
    ];
}
