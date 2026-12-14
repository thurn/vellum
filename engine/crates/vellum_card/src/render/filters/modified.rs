//! What [`crate::Filter::Modified`], [`crate::Filter::Equipped`], [`crate::Filter::Enchanted`]
//! and [`crate::Filter::Multicolored`] say of a noun: "modified creatures you control",
//! "equipped creature", "creature enchanted by an Aura you control", "multicolored creatures
//! you control".

use super::Noun;
use crate::Filter;

/// Adds what `filter`, one of the four, says to `noun`: an adjective before it, or for an Aura
/// its controller controls, "enchanted by an Aura you control" after it.
pub(super) fn add(noun: &mut Noun, filter: Filter) {
    if filter == (Filter::Enchanted { ours: true }) {
        noun.suffix("enchanted by an Aura you control".to_owned());
        return;
    }
    let adjective = if filter == Filter::Modified {
        "modified"
    } else if filter == Filter::Equipped {
        "equipped"
    } else if filter == Filter::Multicolored {
        "multicolored"
    } else {
        "enchanted"
    };
    noun.adjectives.push(adjective.to_owned());
}
