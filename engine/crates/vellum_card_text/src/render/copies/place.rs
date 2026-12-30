//! Where the object lies that a permanent enters as a copy of.

use super::super::filters::Kind;
use crate::effect::Players;
use crate::filter::Filter;
use crate::ids::Zone;

/// What the objects that `of` accepts in `zone` are called, and the words for where they are: "a
/// creature card in a graveyard", "a creature on the battlefield".
pub(super) fn copied_in(of: Filter, zone: Zone) -> (Kind, &'static str) {
    match zone {
        // "In your graveyard": the filter says whose it is, and so says where.
        Zone::Graveyard if of.requires(Filter::Whose(&Players::You)) => {
            (Kind::Card(Some(zone)), "")
        }
        Zone::Graveyard if of.says_put_there() => (Kind::Card(Some(zone)), "in a graveyard"),
        Zone::Graveyard => (Kind::Card(None), "in a graveyard"),
        Zone::Exile => (Kind::Card(None), "in exile"),
        _ => (Kind::Permanent, "on the battlefield"),
    }
}
