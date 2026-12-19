// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Servitor {3}
//! Artifact Creature — Construct, 2/2
//!
//! When this creature enters, create a Blood token. (It's an artifact with "{1}, {T}, Discard a
//! card, Sacrifice this token: Draw a card.")
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::BloodServitor
    .abilities(&[when_enters(&create_tokens(you(), &BLOOD, 1))])
    .card()
    .creating(&[&BLOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::BLOOD_TOKEN;

    const SERVITOR: &str = Card::BloodServitor;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Blood Servitor's Blood pays {1} and a discard to draw a card")
            .battlefield(
                P0,
                &[Card::Forest, Card::Forest, Card::Forest, Card::Forest],
            )
            .hand(P0, &[SERVITOR, Card::Island, Card::Plains])
            .library(P0, &[Card::Mountain, Card::Swamp])
            .actions(&[
                ME.casts(SERVITOR),
                Resolve,
                Resolve,
                ME.controls(BLOOD_TOKEN, 1),
                ME.activates(BLOOD_TOKEN, 0),
                ME.picks(Card::Island),
                Resolve,
                ME.controls(BLOOD_TOKEN, 0),
                ME.tapped(Card::Forest, 4),
                ME.has(Zone::Graveyard, Card::Island, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.has_cards(Zone::Hand, 2),
                THEM.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("A tapped Blood cannot be activated")
            .permanents(P0, &[Permanent::token(BLOOD_TOKEN).tapped()])
            .battlefield(P0, &[Card::Forest])
            .hand(P0, &[SERVITOR, Card::Island])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    ];
}
