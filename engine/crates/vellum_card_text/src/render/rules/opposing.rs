//! Whether a filter is about what an opponent controls.

use crate::effect::Players;
use crate::filter::Filter;

/// Whether the filter asks for what an opponent controls, which Oracle then calls "that
/// creature": "Tap target creature an opponent controls. That creature doesn't untap ...".
pub(super) fn opposing(filter: Filter) -> bool {
    match filter {
        Filter::All(fs) => fs.iter().any(|&f| opposing(f)),
        _ => filter == Filter::Whose(&Players::EachOpponent),
    }
}
