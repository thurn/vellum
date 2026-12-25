//! What casting a spell from a graveyard or from exile costs while a permanent taxes the spells
//! cast from those zones, whoever they belong to ([CR 601.2f]): "The total cost is the mana cost
//! or alternative cost (as determined in rule 601.2b), plus all additional costs and cost
//! increases, and minus all cost reductions." See `Filter::for_each_cast_zone`.
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f

use vellum_card::{Castings, FaceIx, Seat};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const INTERRUPTER: &str = names::AVEN_INTERRUPTER;
const TINYBONES: &str = names::TINYBONES_THE_PICKPOCKET;
const THINK_TWICE: &str = names::THINK_TWICE;
const CREATURE: &str = props::VANILLA.card;
const ISLAND: &str = names::ISLAND;

/// `player` casts Think Twice from their graveyard for its flashback cost.
const fn flashes_back(player: Seat) -> Action {
    Action::Cast {
        player,
        card: THINK_TWICE,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// "Spells your opponents cast from graveyards or from exile cost {2} more to cast."
const TAXED: &[Scenario] = &[
    // The graveyard is another player's: the spell costs its {1}{U} and {2}. Nobody
    // can respond, so the trigger and the spell resolve at once, and the land in hand keeps the
    // second main phase open.
    Scenario::new("A spell an opponent casts from your graveyard costs {2} more")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[TINYBONES])
        .battlefield(P0, &[INTERRUPTER])
        .graveyard(P0, &[CREATURE])
        .hand(P1, &[ISLAND])
        .battlefield(P1, &[TINYBONES, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            THEM.passes(),
            THEM.attacks_with(TINYBONES),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            THEM.chooses(DecisionKind::CastOffer, CREATURE),
            THEM.tapped(ISLAND, 4),
            THEM.controls(CREATURE, 1),
        ]),
    // Flashback costs {2}{U}, so the tax asks for a fifth land.
    Scenario::new("An opponent pays {2} more for a flashback")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[THINK_TWICE])
        .battlefield(P0, &[INTERRUPTER])
        .battlefield(P1, &[ISLAND; 6])
        .graveyard(P1, &[THINK_TWICE])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            flashes_back(P1),
            THEM.tapped(ISLAND, 5),
            Resolve,
            THEM.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Your own spells cast from your graveyard are not taxed")
        .interaction(&[THINK_TWICE])
        .battlefield(P0, &[INTERRUPTER, ISLAND, ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[THINK_TWICE])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            flashes_back(P0),
            ME.tapped(ISLAND, 3),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(INTERRUPTER, TAXED)];
