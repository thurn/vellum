//! Mana restricted to creature spells with no abilities ([CR 106.6]): "Some spells or abilities
//! that produce mana restrict how that mana can be spent". An ability is what a card prints or an
//! effect gives it (see CR 113.12).
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use vellum_engine::Zone;
use vellum_scenario::{Action, Assertion, P0, Scenario};

use crate::{names, props};

const JASMINE: &str = names::JASMINE_BOREAL_OF_THE_SEVEN;
/// {1}{G}, with no abilities.
const BARE: &str = props::GREEN_CREATURE.card;
/// {1}{W}{W}, with flying.
const FLIER: &str = props::FLIER.card;

const EIRDU: &str = names::EIRDU_CARRIER_OF_DAWN;
/// {2}{G}, with no abilities: two creatures can't convoke all of it.
const THREE_DROP: &str = names::CENTAUR_COURSER;

const fn can_cast(card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card,
        available,
    })
}

const BARE_SPELLS: &[Scenario] = &[
    Scenario::new("Jasmine Boreal's mana pays only for a creature spell with no abilities")
        .battlefield(P0, &[JASMINE, names::PLAINS])
        .hand(P0, &[BARE, FLIER])
        .actions(&[can_cast(BARE, true), can_cast(FLIER, false)]),
    Scenario::new("Jasmine Boreal's mana doesn't pay for a spell that is given convoke")
        .interaction(&[EIRDU])
        .battlefield(P0, &[JASMINE, EIRDU])
        // Ornithopter costs nothing, so that player 0 keeps priority.
        .hand(P0, &[THREE_DROP, names::ORNITHOPTER])
        .actions(&[can_cast(THREE_DROP, false)]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(JASMINE, BARE_SPELLS)];
