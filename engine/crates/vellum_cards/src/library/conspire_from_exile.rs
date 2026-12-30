//! Rules-library scenarios for conspire that spells have only where they are cast from a listed
//! zone, "Each noncreature spell you cast from exile has conspire" (see CR 702.78a).

use vellum_card::{Castings, FaceIx, TurnStep};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const RASSILON: &str = names::RASSILON_THE_WAR_PRESIDENT;
const SPELL: &str = names::DISFIGURE;
/// A black creature, to tap beside Rassilon.
const BLACK: &str = props::FLASH_CREATURE.card;

pub const CONSPIRE_FROM_EXILE: &[Scenario] = &[
    // Rassilon exiles the spell in my upkeep. It and the copy each give a creature -2/-2.
    Scenario::new("A spell Rassilon lets me cast from exile conspires")
        .interaction(&[SPELL])
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[RASSILON, BLACK, names::SWAMP])
        .library(P0, &[SPELL, names::ISLAND])
        .battlefield(P1, &[props::GREEN_CREATURE.card, props::FLIER.card])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.life(18),
            Action::Cast {
                player: P0,
                card: SPELL,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets(props::GREEN_CREATURE.card),
            ME.chooses(DecisionKind::ChooseObject, RASSILON),
            ME.tapped(RASSILON, 1),
            ME.tapped(BLACK, 1),
            stack(2),
            Resolve,
            ME.targets(props::FLIER.card),
            stack(2),
            Resolve,
            THEM.has(Zone::Graveyard, props::FLIER.card, 1),
            Resolve,
            THEM.has(Zone::Graveyard, props::GREEN_CREATURE.card, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(RASSILON, CONSPIRE_FROM_EXILE)];
