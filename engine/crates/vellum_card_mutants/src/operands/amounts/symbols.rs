//! Neighbouring values of a devotion ([`Amount::Devotion`]) and of a count of mana symbols
//! ([`Amount::ManaSymbols`]).

use vellum_card::{Amount, Colors, Objects, Players};

use super::super::super::Neighbours;
use super::{chooser, objects as other_objects};

/// The devotion of other players to the same colors.
pub(super) fn devotion(players: Players, colors: Colors) -> Neighbours<Amount> {
    chooser(players)
        .into_iter()
        .map(|(name, players)| (name, Amount::Devotion { players, colors }))
        .collect()
}

/// The symbols of other objects, and those of the next color in the order white, blue, black, red,
/// green.
pub(super) fn neighbours(objects: Objects, colors: Colors) -> Neighbours<Amount> {
    let mut out: Neighbours<Amount> = other_objects(objects)
        .into_iter()
        .map(|(name, objects)| (name, Amount::ManaSymbols { objects, colors }))
        .collect();
    let next = Colors((colors.0 << 1 | colors.0 >> 4) & Colors::ALL.0);
    out.push((
        "symbols of the next color".to_owned(),
        Amount::ManaSymbols {
            objects,
            colors: next,
        },
    ));
    out
}
