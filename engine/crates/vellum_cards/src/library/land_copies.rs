//! A land that enters as a copy of a land card in a graveyard: "You may have this land enter
//! tapped as a copy of any land card in a graveyard" (see [CR 707.5]): "An object that enters the
//! battlefield “as a copy” or “that's a copy” of another object becomes a copy as it enters the
//! battlefield."
//!
//! [CR 707.5]: https://yawgatog.com/resources/magic-rules/#R7075

use crate::{names, props};
use vellum_card::Subtype;
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

const DEEPS: &str = names::ECHOING_DEEPS;
const TUNDRA: &str = props::NONBASIC_LAND.card;
/// "Watery Grave enters tapped unless you pay 2 life."
const SHOCK_LAND: &str = names::WATERY_GRAVE;
/// "When this land enters, you gain 2 life."
const FOUNTAIN: &str = names::RADIANT_FOUNTAIN;
/// "As this land enters, choose a creature type."
const COURTYARD: &str = names::SECLUDED_COURTYARD;
/// "If this land would enter, sacrifice a Forest instead."
const HEART: &str = names::HEART_OF_YAVIMAYA;

const COPIES_A_LAND_CARD: &[Scenario] = &[
    Scenario::new("The land enters tapped as a copy of an opponent's land card, and is a Cave")
        .hand(P0, &[DEEPS])
        .graveyard(P1, &[TUNDRA])
        .actions(&[
            ME.plays(DEEPS),
            ME.picks_up_to(TUNDRA),
            ME.controls(TUNDRA, 1),
            ME.tapped(TUNDRA, 1),
            ME.has_subtype(TUNDRA, Subtype::Cave, true),
            ME.has_subtype(TUNDRA, Subtype::Island, true),
            THEM.has(Zone::Graveyard, TUNDRA, 1),
        ]),
    Scenario::new("The land that copies nothing enters untapped")
        .hand(P0, &[DEEPS])
        .graveyard(P0, &[TUNDRA])
        .actions(&[
            ME.plays(DEEPS),
            ME.done_picking(),
            ME.controls(DEEPS, 1),
            ME.tapped(DEEPS, 0),
        ]),
    Scenario::new("With no land card in a graveyard the land enters as itself, untapped")
        .hand(P0, &[DEEPS])
        .graveyard(P0, &[props::VANILLA.card])
        .actions(&[ME.plays(DEEPS), ME.controls(DEEPS, 1), ME.tapped(DEEPS, 0)]),
    Scenario::new("The copy's own ability triggers as it enters")
        .interaction(&[FOUNTAIN])
        .hand(P0, &[DEEPS])
        .graveyard(P0, &[FOUNTAIN])
        .actions(&[
            ME.plays(DEEPS),
            ME.picks_up_to(FOUNTAIN),
            stack(1),
            Resolve,
            ME.life(22),
            ME.tapped(FOUNTAIN, 1),
        ]),
    Scenario::new("The copy of a land that asks for life enters tapped and asks for none")
        .interaction(&[SHOCK_LAND])
        .hand(P0, &[DEEPS])
        .graveyard(P0, &[SHOCK_LAND])
        .actions(&[
            ME.plays(DEEPS),
            ME.picks_up_to(SHOCK_LAND),
            ME.tapped(SHOCK_LAND, 1),
            ME.life(20),
        ]),
    Scenario::new("The copy chooses the creature type the copied land asks for")
        .interaction(&[COURTYARD, names::SHIVAN_DRAGON, names::LLANOWAR_ELVES])
        .battlefield(P0, &[names::SHIVAN_DRAGON, names::LLANOWAR_ELVES])
        .hand(P0, &[DEEPS])
        .graveyard(P0, &[COURTYARD])
        .actions(&[
            ME.plays(DEEPS),
            ME.picks_up_to(COURTYARD),
            ME.chooses_named("Dragon"),
            ME.tapped(COURTYARD, 1),
            ME.has_subtype(COURTYARD, Subtype::Cave, true),
        ]),
    Scenario::new("The copy pays the cost the copied land enters only for")
        .interaction(&[HEART])
        .battlefield(P0, &[names::FOREST])
        .hand(P0, &[DEEPS])
        .graveyard(P0, &[HEART])
        .actions(&[
            ME.plays(DEEPS),
            ME.picks_up_to(HEART),
            ME.has(Zone::Graveyard, names::FOREST, 1),
            ME.controls(HEART, 1),
            ME.tapped(HEART, 1),
        ]),
    Scenario::new("The copy is put into the graveyard when the copied land's cost can't be paid")
        .interaction(&[HEART])
        .hand(P0, &[DEEPS])
        .graveyard(P0, &[HEART])
        .actions(&[
            ME.plays(DEEPS),
            ME.picks_up_to(HEART),
            ME.controls(HEART, 0),
            ME.has(Zone::Graveyard, DEEPS, 1),
        ]),
    Scenario::new("A copy of another such card copies nothing more")
        .hand(P0, &[DEEPS])
        .graveyard(P0, &[DEEPS, TUNDRA])
        .actions(&[
            ME.plays(DEEPS),
            ME.picks_up_to(DEEPS),
            ME.controls(DEEPS, 1),
            ME.tapped(DEEPS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(DEEPS, COPIES_A_LAND_CARD)];
