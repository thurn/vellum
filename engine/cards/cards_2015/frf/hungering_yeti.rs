// Generated from the card store by `just card header`: notes go below the end marker.
//! Hungering Yeti {4}{R}
//! Creature — Yeti, 4/4
//!
//! As long as you control a green or blue permanent, you may cast this spell as though it had
//! flash. (You may cast it any time you could cast an instant.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "As long as you control a green or blue permanent".
static GREEN_OR_BLUE_PERMANENT: Condition = exists(&permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Colors(Colors::GREEN),
        Filter::Colors(Colors::BLUE),
    ]),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::HungeringYeti
    .flash_if(&GREEN_OR_BLUE_PERMANENT)
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const YETI: &str = Card::HungeringYeti;
    const BEARS: &str = Card::GrizzlyBears;
    const BOLT: &str = Card::LightningBolt;
    const GOLD: &str = Card::BurningTreeEmissary;
    const fn mountains_and(creature: &'static str) -> [&'static str; 6] {
        let mut cards = [Card::Mountain; 6];
        cards[5] = creature;
        cards
    }

    pub const SCENARIOS: &[Scenario] = &[
        // A green spell on the stack is not a permanent, so the Yeti keeps sorcery timing.
        Scenario::new("A green spell on the stack does not give Hungering Yeti flash")
            .interaction(&[BOLT])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[BEARS, YETI, BOLT])
            // Pass and the Lightning Bolt, but not the Yeti.
            .actions(&[ME.casts(BEARS), ME.deciding(DecisionKind::Priority, 2)]),
        // The permanent is checked only as the cast begins: removing it in response changes
        // nothing.
        Scenario::new("Hungering Yeti cast with flash resolves after the green permanent leaves")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Mountain, Card::Mountain])
            .battlefield(P1, &mountains_and(BEARS))
            .hand(P0, &[BOLT, BOLT])
            .hand(P1, &[YETI])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.passes(),
                THEM.casts(YETI),
                ME.casts(BOLT),
                ME.targets(BEARS),
                Resolve,
                THEM.controls(BEARS, 0),
                Resolve,
                THEM.controls(YETI, 1),
            ]),
        Scenario::new("A multicolored permanent gives Hungering Yeti flash")
            .interaction(&[BOLT, GOLD])
            .battlefield(P0, &[Card::Mountain])
            .battlefield(P1, &mountains_and(GOLD))
            .hand(P0, &[BOLT])
            .hand(P1, &[YETI])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                THEM.casts(YETI),
                Resolve,
                THEM.controls(YETI, 1),
            ]),
    ];
}
