// Generated from the card store by `just card header`: notes go below the end marker.
//! Galactic Wayfarer {2}{G}
//! Creature — Human Scout, 3/3
//!
//! When this creature enters, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice
//! this token: Search your library for a basic land card, put it onto the battlefield tapped, then
//! shuffle.")
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::GalacticWayfarer
    .abilities(&[when_enters(&create_tokens(you(), &LANDER, 1))])
    .card()
    .creating(&[&LANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::LANDER_TOKEN;

    const WAYFARER: &str = Card::GalacticWayfarer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Galactic Wayfarer's Lander finds a basic land that enters tapped")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[WAYFARER])
            .library(P0, &[Prop::NonbasicLand, Card::Plains, Card::Island])
            .actions(&[
                ME.casts(WAYFARER),
                Resolve,
                Resolve,
                ME.controls(LANDER_TOKEN, 1),
                ME.activates(LANDER_TOKEN, 0),
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.controls(LANDER_TOKEN, 0),
                ME.controls(Card::Plains, 1),
                ME.tapped(Card::Plains, 1),
                ME.tapped(Card::Forest, 5),
                ME.has(Zone::Library, Prop::NonbasicLand, 1),
            ]),
        Scenario::new("A tapped Lander cannot be activated")
            .permanents(P0, &[Permanent::token(LANDER_TOKEN).tapped()])
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .hand(P0, &[WAYFARER, Card::Forest])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    ];
}
