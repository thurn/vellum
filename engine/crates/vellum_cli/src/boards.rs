//! The boards UI fixtures start from: each a scenario's setup, and the actions that play it
//! into the moment its fixture shows. A [`Scripted`] agent in each seat takes that seat's
//! actions in order as the session asks its decisions, so a fixture built on a board shows the
//! same game however the agents are tuned or the decks change.

mod assist;
mod attractions;
mod behold;
mod choices;
mod coins;
mod combat;
mod commander;
mod conversion;
mod copies;
mod costs;
mod designations;
mod foretell;
mod innistrad;
mod landfall;
mod many;
mod mayhem;
mod picks;
mod prowl;
mod reconfigure;
mod saga;
mod script;
mod shapes;
mod shared;
mod shorthand;
mod stack;
mod station;
mod stickers;
mod table;
mod tables;
mod targets;
mod teams;
mod upkeep;
mod verbs;

use vellum_scenario::Scenario;

pub use self::script::{Scripted, Shared, lock};

/// Every board, by name, in groups.
pub const BOARDS: &[&[Scenario]] = &[
    coins::COINS,
    combat::COMBAT,
    commander::COMMANDER,
    conversion::CONVERSION,
    stack::STACK,
    saga::SAGA,
    reconfigure::RECONFIGURE,
    station::STATION,
    stickers::STICKERS,
    targets::TARGETS,
    picks::PICKS,
    choices::CHOICES,
    copies::COPIES,
    costs::COSTS,
    foretell::FORETELL,
    assist::ASSIST,
    attractions::ATTRACTIONS,
    behold::BEHOLD,
    innistrad::INNISTRAD,
    landfall::LANDFALL,
    many::MANY,
    mayhem::MAYHEM,
    prowl::PROWL,
    table::TABLE,
    designations::DESIGNATIONS,
    verbs::VERBS,
    shapes::SHAPES,
    shared::SHARED,
    upkeep::UPKEEP,
    teams::TEAMS,
];

/// The board named `name`.
pub fn named(name: &str) -> Result<&'static Scenario, String> {
    BOARDS
        .iter()
        .flat_map(|group| group.iter())
        .find(|b| b.name == name)
        .ok_or_else(|| format!("no board is named {name:?}"))
}
