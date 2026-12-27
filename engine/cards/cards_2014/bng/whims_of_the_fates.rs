// Generated from the card store by `just card header`: notes go below the end marker.
//! Whims of the Fates {5}{R}
//! Sorcery
//!
//! Starting with you, each player separates all permanents they control into three piles. Then each
//! player chooses one of their piles at random and sacrifices those permanents. (Piles can be
//! empty.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhimsOfTheFates
    .abilities(&[Ability::spell().effect(&sacrifice_random_pile(3, Filter::Any))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEAR: &str = Prop::GreenCreature;

    const LANDS: &[&str] = &[
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Forest,
        Card::Forest,
        Card::Forest,
    ];

    /// Each pile of a player holds the same cards, so the outcome does not depend on chance.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("each player sacrifices one of three piles that are alike")
                .battlefield(P0, LANDS)
                .battlefield(P1, &[BEAR; 3])
                .hand(P0, &[Card::WhimsOfTheFates])
                .actions(&[
                    ME.casts(Card::WhimsOfTheFates),
                    Resolve,
                    ME.picks_up_to(Card::Mountain),
                    ME.picks_up_to(Card::Forest),
                    ME.done_picking(),
                    ME.picks_up_to(Card::Mountain),
                    ME.picks_up_to(Card::Forest),
                    ME.done_picking(),
                    THEM.controls(BEAR, 3),
                    THEM.picks_up_to(BEAR),
                    THEM.done_picking(),
                    THEM.picks_up_to(BEAR),
                    THEM.done_picking(),
                    ME.controls(Card::Mountain, 2),
                    ME.controls(Card::Forest, 2),
                    ME.has(Zone::Graveyard, Card::Mountain, 1),
                    ME.has(Zone::Graveyard, Card::Forest, 1),
                    THEM.controls(BEAR, 2),
                    THEM.has(Zone::Graveyard, BEAR, 1),
                ]),
        ];
}
