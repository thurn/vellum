//! "For each card type, you may exile a card of that type from among them", and the cards
//! named afterwards as "the exiled cards"
//! ([CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "If an object has an
//! activated or triggered ability printed on it that instructs a player to exile one or more
//! cards and an ability printed on it that refers either to "the exiled cards" or to cards
//! "exiled with [this object]," these abilities are linked."

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve};

use crate::names;

const PORTENT: &str = names::PORTENT_OF_CALAMITY;
const COUNTERSPELL_CARD: &str = names::COUNTERSPELL;
const BEARS: &str = names::GRIZZLY_BEARS;

/// Three cards exiled are fewer than the four that allow a cast, so all of them go to the
/// hand. The card below the three revealed stays in the library.
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Portent of Calamity for 3 exiles three card types and returns them all")
            .battlefield(P0, &[names::ISLAND; 4])
            .hand(P0, &[PORTENT])
            .library(
                P0,
                &[COUNTERSPELL_CARD, BEARS, names::ISLAND, names::PLAINS],
            )
            .actions(&[
                ME.casts(PORTENT),
                ME.x(3),
                Resolve,
                ME.chooses(DecisionKind::ChooseUpTo, COUNTERSPELL_CARD),
                ME.chooses(DecisionKind::ChooseUpTo, BEARS),
                ME.chooses(DecisionKind::ChooseUpTo, names::ISLAND),
                ME.has(Zone::Hand, COUNTERSPELL_CARD, 1),
                ME.has(Zone::Hand, BEARS, 1),
                ME.has(Zone::Hand, names::ISLAND, 1),
                ME.has_cards(Zone::Exile, 0),
                ME.has_cards(Zone::Graveyard, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(PORTENT, SCENARIOS)];
