// Generated from the card store by `just card header`: notes go below the end marker.
//! Argothian Opportunist {2}{G}
//! Creature — Human Scout, 3/2
//!
//! When this creature enters, create a tapped Powerstone token. (It's an artifact with "{T}: Add
//! {C}. This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::ArgothianOpportunist
    .abilities(&[when_enters(&create_tapped_tokens(you(), &POWERSTONE, 1))])
    .card()
    .creating(&[&POWERSTONE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::POWERSTONE_TOKEN;

    const OPPORTUNIST: &str = Card::ArgothianOpportunist;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Argothian Opportunist's Powerstone enters tapped")
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[OPPORTUNIST])
            .actions(&[
                ME.casts(OPPORTUNIST),
                Resolve,
                Resolve,
                ME.controls(POWERSTONE_TOKEN, 1),
                ME.tapped(POWERSTONE_TOKEN, 1),
            ]),
        Scenario::new("Powerstone mana cannot cast a nonartifact spell, nor pay {W}")
            .permanents(
                P0,
                &[
                    Permanent::token(POWERSTONE_TOKEN),
                    Permanent::token(POWERSTONE_TOKEN),
                ],
            )
            .battlefield(P0, &[Card::Forest])
            .hand(P0, &[OPPORTUNIST, Card::Forest, Prop::Artifact])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
        Scenario::new("Powerstone mana casts an artifact spell and pays for equip")
            .permanents(
                P0,
                &[
                    Permanent::token(POWERSTONE_TOKEN),
                    Permanent::token(POWERSTONE_TOKEN),
                ],
            )
            .battlefield(P0, &[OPPORTUNIST])
            .hand(P0, &[Prop::Equipment])
            .actions(&[
                ME.casts(Prop::Equipment),
                Resolve,
                ME.controls(Prop::Equipment, 1),
                ME.activates(Prop::Equipment, 1),
                Resolve,
                ME.tapped(POWERSTONE_TOKEN, 2),
                ME.pt(OPPORTUNIST, 4, 3),
            ]),
    ];
}
