//! What [`crate::Filter::Modified`], [`crate::Filter::Equipped`], [`crate::Filter::Enchanted`],
//! [`crate::Filter::EnchantedByYou`] and [`crate::Filter::Multicolored`] say of a noun: "modified creatures you control",
//! "equipped creature", "creature enchanted by an Aura you control", "multicolored creatures
//! you control".

use super::Noun;
use crate::Filter;

/// Adds what `filter`, one of the five, says to `noun`: an adjective before it, or for an Aura
/// its controller or the filter's reader controls, "enchanted by an Aura you control" after it.
pub(super) fn add(noun: &mut Noun, filter: Filter) {
    // "Monocolored creature": exactly one color has a word of its own.
    if filter == Filter::ColorCount(1) {
        noun.adjectives.push("monocolored".to_owned());
        return;
    }
    if let Filter::ColorCount(n) = filter {
        let count = match n {
            2 => "two colors".to_owned(),
            3 => "three colors".to_owned(),
            4 => "four colors".to_owned(),
            5 => "five colors".to_owned(),
            _ => format!("{n} colors"),
        };
        noun.suffix(format!("that's exactly {count}"));
        return;
    }
    if matches!(
        filter,
        Filter::Enchanted { ours: true } | Filter::EnchantedByYou
    ) {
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
