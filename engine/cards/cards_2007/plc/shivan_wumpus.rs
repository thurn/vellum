// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Wumpus {3}{R}
//! Creature — Beast, 6/6
//!
//! Trample
//! When this creature enters, any player may sacrifice a land of their choice. If a player does,
//! put this creature on top of its owner's library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanWumpus
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&for_each_player(
        each_player(),
        &sequence(&[
            may_pay_cost(
                that_player(),
                Cost::part(&CostPart::sacrifice(Filter::Types(Types::LAND))),
            ),
            if_then(
                Condition::Did,
                &put_into_library(this(), LibraryPosition::Top),
            ),
        ]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WUMPUS: &str = "Shivan Wumpus";

    pub const SCENARIOS: &[Scenario] = &[
        // Its controller is asked first and keeps their lands.
        Scenario::new("Shivan Wumpus goes on top when an opponent sacrifices a land")
            .battlefield(P0, &[Card::Mountain; 4])
            .hand(P0, &[WUMPUS])
            .library(P0, &[Card::Plains])
            .battlefield(P1, &[Card::Island])
            .actions(&[
                ME.casts(WUMPUS),
                Resolve,
                Resolve,
                ME.done_picking(),
                THEM.picks_up_to(Card::Island),
                THEM.has_cards(Zone::Graveyard, 1),
                ME.library_top(&[WUMPUS]),
            ]),
    ];
}
