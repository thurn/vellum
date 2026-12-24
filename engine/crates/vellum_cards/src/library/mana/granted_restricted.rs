//! A restricted mana ability that a continuous effect grants: "Artifacts you control have "{T}:
//! Add {U}. Spend this mana only to cast a spell from anywhere other than your hand."" The
//! permanent with the ability is what taps, and its mana pays only what the restriction accepts
//! ([CR 106.6]): "Some spells or abilities that produce mana restrict how that mana can be
//! spent".
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use vellum_engine::Zone;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve};

use crate::names;

pub const MMMENON: &str = names::MMMENON_THE_RIGHT_HAND;

const SCIMITAR: &str = names::LEONIN_SCIMITAR;

pub const FROM_OUTSIDE_THE_HAND: &[Scenario] = &[
    Scenario::new("An artifact's granted mana casts the artifact on top of the library")
        .battlefield(P0, &[MMMENON, SCIMITAR])
        .library(P0, &[names::SOL_RING, names::ISLAND])
        .actions(&[
            ME.casts(names::SOL_RING),
            ME.tapped(SCIMITAR, 1),
            Resolve,
            ME.controls(names::SOL_RING, 1),
        ]),
    Scenario::new("An artifact's granted mana can't cast an artifact from the hand")
        .battlefield(P0, &[MMMENON, SCIMITAR, names::ISLAND])
        .hand(P0, &[names::SOL_RING])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.casts(names::SOL_RING),
            ME.tapped(SCIMITAR, 0),
            ME.tapped(names::ISLAND, 1),
            Resolve,
            ME.controls(names::SOL_RING, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
];
