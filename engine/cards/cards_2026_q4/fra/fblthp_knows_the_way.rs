// Generated from the card store by `just card header`: notes go below the end marker.
//! Fblthp, Knows the Way {X}{G}{G}
//! Legendary Creature — Homunculus Scout, */2
//!
//! Domain — Fblthp's power is equal to the number of basic land types among lands you control.
//! When Fblthp enters, search your library for up to X basic land cards with different names,
//! reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FblthpKnowsTheWay
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Distinct(
                Quality::BasicLandType,
                &permanents(Filter::All(&[land(), yours()])),
            ))],
        })
        .domain(),
        when_enters(&Effect::Search {
            player: you(),
            filter: Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]),
            count: Amount::X,
            found: Found::DifferentNamesRevealToHand,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FBLTHP: &str = Card::FblthpKnowsTheWay;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Fblthp finds only one of two basic lands with the same name")
                .battlefield(P0, &[Card::Forest; 4])
                .hand(P0, &[FBLTHP])
                .library(P0, &[Card::Forest, Card::Forest])
                .actions(&[
                    ME.casts(FBLTHP),
                    ME.x(2),
                    Resolve,
                    Resolve,
                    ME.picks_up_to(Card::Forest),
                    ME.has(Zone::Hand, Card::Forest, 1),
                    ME.has(Zone::Library, Card::Forest, 1),
                ]),
        ];
}
