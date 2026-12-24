//! The words of a part that gives something with no value of its own, or that adds card types.

use super::super::words::{a_types, plural_types};
use crate::characteristics::Types;
use crate::continuous::Modification;

/// What a part that gains something with no value of its own gains: "gains escape", "gains
/// retrace", or "gain all creature types" as Mirror Entity says.
pub(super) fn gained(modification: Modification) -> &'static str {
    if let Modification::AddEveryCreatureType = modification {
        "all creature types"
    } else if let Modification::AddEveryBasicLandType = modification {
        "all basic land types"
    } else if let Modification::GrantRetrace = modification {
        "retrace"
    } else if let Modification::GrantMayhem = modification {
        "mayhem"
    } else {
        "escape"
    }
}

/// Adding card types keeps the object's existing types.
pub(super) fn add_card_types(set: Types, plural: bool) -> String {
    let (verb, possessive) = if plural {
        ("become", "their")
    } else {
        ("becomes", "its")
    };
    let types = if plural {
        plural_types(set)
    } else {
        a_types(set)
    };
    format!("{verb} {types} in addition to {possessive} other types")
}
