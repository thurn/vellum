// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorched Earth {X}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard X land cards.
//! Destroy X target lands.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

/// "Discard X land cards."
const DISCARD_X_LANDS: CostPart = CostPart::Chosen(
    CostAction::Discard,
    Chosen {
        zone: Zone::Hand,
        filter: Filter::Types(Types::LAND),
        other: false,
        measure: Measure::ExactlyX,
    },
);

pub static CARD: CardDef = Printed::ScorchedEarth
    .additional_cost(&[DISCARD_X_LANDS])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EARTH: &str = Card::ScorchedEarth;
    const BEARS: &str = Card::GrizzlyBears;
    const LANDS: &[&str] = &[Card::Mountain; 3];
    const ELF: &str = Card::BloodbraidElf;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Scorched Earth discards the land card picked and destroys X lands")
            .battlefield(P0, LANDS)
            .hand(P0, &[EARTH, Card::Forest, Card::Island, BEARS])
            .battlefield(P1, &[Card::Swamp, Card::Plains])
            .actions(&[
                ME.casts(EARTH),
                ME.x(1),
                ME.targets(Card::Swamp),
                ME.picks(Card::Forest),
                Resolve,
                ME.has(Zone::Graveyard, Card::Forest, 1),
                ME.has(Zone::Hand, Card::Island, 1),
                ME.has(Zone::Hand, BEARS, 1),
                THEM.has(Zone::Graveyard, Card::Swamp, 1),
                THEM.controls(Card::Plains, 1),
            ]),
        // CR 107.3b: cast without paying {X}{R}, X can only be 0, whatever lands are in hand.
        Scenario::new("Scorched Earth cascaded into destroys and discards nothing")
            .interaction(&[ELF])
            .battlefield(
                P0,
                &[Card::Mountain, Card::Mountain, Card::Forest, Card::Forest],
            )
            .hand(P0, &[ELF, Card::Island])
            .library(P0, &[EARTH])
            .battlefield(P1, &[Card::Swamp])
            .actions(&[
                ME.casts(ELF),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, EARTH),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
                ME.has(Zone::Graveyard, EARTH, 1),
                THEM.controls(Card::Swamp, 1),
            ]),
        Scenario::new("Scorched Earth with an X of zero discards and destroys nothing")
            .battlefield(P0, LANDS)
            .hand(P0, &[EARTH, Card::Forest])
            .battlefield(P1, &[Card::Swamp])
            .actions(&[
                ME.casts(EARTH),
                ME.x(0),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
                THEM.controls(Card::Swamp, 1),
            ]),
    ];
}
