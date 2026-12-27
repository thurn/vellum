// Generated from the card store by `just card header`: notes go below the end marker.
//! Valley Rannet {4}{R}{G}
//! Creature — Beast, 6/3
//!
//! Mountaincycling {2}, forestcycling {2} ({2}, Discard this card: Search your library for a
//! Mountain or Forest card, reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValleyRannet
    .abilities(&[
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Mountain)),
        ),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Forest)),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RANNET: &str = Card::ValleyRannet;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Valley Rannet forestcycles for a Forest and draws nothing")
                .battlefield(P0, &[Card::Mountain, Card::Mountain])
                .hand(P0, &[RANNET])
                .library(P0, &[Card::Mountain, Card::Forest, Card::Island])
                .actions(&[
                    ME.activates(RANNET, 1),
                    Resolve,
                    ME.picks_up_to(Card::Forest),
                    ME.has(Zone::Graveyard, RANNET, 1),
                    ME.has(Zone::Hand, Card::Forest, 1),
                    ME.has_cards(Zone::Hand, 1),
                ]),
        ];
}
