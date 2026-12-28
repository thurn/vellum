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
    } else if let Modification::GrantJumpStart = modification {
        "jump-start"
    } else if let Modification::GrantBeamMeUp { .. } = modification {
        "beam me up"
    } else if let Modification::GrantMiracle(_) = modification {
        "miracle"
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
    // "Becomes an artifact creature": those words already keep the other card types
    // ([CR 205.1b](https://yawgatog.com/resources/magic-rules/#R2051b): "these effects also
    // allow the object to retain all of its prior card types and subtypes").
    if set == Types::ARTIFACT.union(Types::CREATURE) {
        return format!("{verb} {types}");
    }
    format!("{verb} {types} in addition to {possessive} other types")
}
