//! What the cards of a game ask about what happened earlier in the turn, as the table finds it
//! before giving each question a place.
//!
//! Implements: none. Lists the questions for which the game keeps a record.

use vellum_card::{CounterKind, Filter, ZoneMoves};

#[cfg(doc)]
use super::{
    DISCARDED_FILTER_PLACES, MET_PLACES, MOVE_PLACES, REMOVED_KIND_PLACES, SACRIFICED_FILTER_PLACES,
};
use crate::memos::Met;
use crate::trackers::AsCast;

/// What the cards of a game ask about what happened earlier in the turn: the filters of each
/// question, each once, in the order the cards name them.
#[derive(Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is a separate question of the game's cards"
)]
pub(crate) struct HistoryFilters {
    /// The kinds of spell cast, those of a "first spell" question among them.
    pub(crate) cast: Vec<&'static Filter>,
    /// The kinds of attacker declared.
    pub(crate) attack: Vec<&'static Filter>,
    /// The kinds of source that dealt a player combat damage.
    pub(crate) damager: Vec<&'static Filter>,
    /// Whether a spell may ask for a source with a creature type that no card of the game names.
    pub(crate) unnamed_damager: bool,
    /// The kinds of permanent that entered.
    pub(crate) entry: Vec<&'static Filter>,
    /// The kinds of permanent sacrificed.
    pub(crate) sacrifice: Vec<&'static Filter>,
    /// The kinds of creature that crewed the Vehicle that asks.
    pub(crate) crewer: Vec<&'static Filter>,
    /// The kinds of object that damaged a permanent or were in a block with it.
    pub(crate) met: Vec<Met>,
    /// The cards that ask how often a player cycled a card with their name, by their place in the
    /// game's table.
    pub(crate) cycled: Vec<usize>,
    /// The cards that ask whether a player cast another spell with their name, by their place in
    /// the game's table.
    pub(crate) named_casts: Vec<usize>,
    /// The names cards give the creatures that dealt a player combat damage this game.
    pub(crate) combat_victims: Vec<&'static str>,
    /// The moves between zones that tallies count, at most [`MOVE_PLACES`].
    pub(crate) moves: Vec<ZoneMoves>,
    /// The kinds of counter tallies count the removals of, at most [`REMOVED_KIND_PLACES`].
    pub(crate) removed: Vec<CounterKind>,
    /// The die results that cards ask whether a player rolled, at most
    /// [`crate::trackers::ROLLED_VALUE_PLACES`].
    pub(crate) rolled: Vec<i64>,
    pub(crate) paid_from: Vec<vellum_card::Subtype>,
    /// The questions that count permanents, each once, at most [`MET_PLACES`]
    /// ([`HistoryFilters::count_once`]).
    pub(crate) met_counts: Vec<Met>,
    /// The kinds of permanent a player put a counter on.
    pub(crate) countered: Vec<&'static Filter>,
    /// The kinds of permanent whose sacrifices are counted, at most
    /// [`SACRIFICED_FILTER_PLACES`].
    pub(crate) sacrificed: Vec<&'static Filter>,
    /// The kinds of card whose discards are counted, at most [`DISCARDED_FILTER_PLACES`].
    pub(crate) discarded: Vec<Filter>,
    /// The kinds of token whose creations are counted, at most
    /// [`crate::trackers::CREATED_FILTER_PLACES`].
    pub(crate) created: Vec<&'static Filter>,
    /// Whether some ability triggers on what mana paid for ([`vellum_card::ManaEvent::PaidFromSubtype`]).
    pub(crate) payments: bool,
    /// Whether some ability triggers on how much mana was spent to activate another
    /// ([`vellum_card::ManaEvent::ActivatesSpending`]).
    pub(crate) activation_mana: bool,
    /// The kinds of spell whose greatest mana value is read.
    pub(crate) greatest_casts: Vec<&'static Filter>,
    /// The kinds of creature whose total power as they died is read, at most
    /// [`crate::trackers::POWER_DIED_FILTERS`].
    pub(crate) power_died: Vec<&'static Filter>,
    /// Whether some card asks whether another permanent entered.
    pub(crate) ranks_entries: bool,
    /// Whether some card asks whether a spell was the first of a kind.
    pub(crate) first_casts: bool,
    /// Whether some card asks that without counting the spell it was.
    pub(crate) ranks_casts: bool,
    /// Whether some card asks whether a player cast another spell matching a filter
    /// ([`vellum_card::Condition::CastAnother`]).
    pub(crate) cast_another: bool,
    /// What each face asks as its spell becomes cast.
    pub(crate) as_cast: Vec<AsCast>,
}
