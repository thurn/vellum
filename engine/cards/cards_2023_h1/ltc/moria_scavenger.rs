// Generated from the card store by `just card header`: notes go below the end marker.
//! Moria Scavenger {1}{B}{R}
//! Creature — Orc Rogue, 1/4
//!
//! Deathtouch, haste
//! {T}, Discard a card: Draw a card. If the discarded card was a creature card, amass Orcs 1. (Put
//! a +1/+1 counter on an Army you control. It's also an Orc. If you don't control an Army, create a
//! 0/0 black Orc Army creature token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::MoriaScavenger
    .keywords(Keywords::DEATHTOUCH.union(Keywords::HASTE))
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .effect(&sequence(&[
        draw(you(), 1),
        if_then(
            Condition::Is(
                Objects::Paid(CostAction::Discard),
                Filter::Types(Types::CREATURE),
            ),
            &amass(crate::tokens::ORCS, 1),
        ),
    ]))])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARMY: &str = "Orc Army Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Moria Scavenger chooses which of two Armies grows")
                .hand(P0, &["Grizzly Bears"])
                .library(P0, &["Island"; 3])
                .permanents(
                    P0,
                    &[
                        Permanent::new("Moria Scavenger"),
                        Permanent::token(ARMY).counters(CounterKind::PlusOne, 1),
                        Permanent::token(ARMY)
                            .counters(CounterKind::PlusOne, 3)
                            .tapped(),
                    ],
                )
                .actions(&[
                    ME.activates("Moria Scavenger", 0),
                    Resolve,
                    ME.picks(ARMY),
                    ME.has(Zone::Battlefield, ARMY, 2),
                    ME.has(Zone::Graveyard, "Grizzly Bears", 1),
                ]),
        ];
}
