//! The words of a part that gives something with no value of its own, or that adds card types.

use super::super::words::{a_types, keywords, list, plural_types};
use crate::characteristics::Types;
use crate::continuous::Modification;
use crate::target::TargetSpec;

/// What a part that gains something with no value of its own gains: "gains escape", "gains
/// retrace", or "gain all creature types" as Mirror Entity says.
pub(super) fn gained(modification: Modification) -> &'static str {
    if let Modification::AddEveryCreatureType = modification {
        "all creature types"
    } else if let Modification::AddEveryBasicLandType = modification {
        "all basic land types"
    } else if let Modification::AddEveryNonbasicLandType = modification {
        "all nonbasic land types"
    } else if let Modification::AddEveryLandType = modification {
        "all land types"
    } else if let Modification::GrantRetrace = modification {
        "retrace"
    } else if let Modification::GrantJumpStart = modification {
        "jump-start"
    } else if let Modification::GrantEncoreForManaValue = modification {
        "encore {X}, where X is its mana value"
    } else if let Modification::GrantBeamMeUp { .. } = modification {
        "beam me up"
    } else if let Modification::GrantMiracle(_) | Modification::GrantMiracleReduced(_) =
        modification
    {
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

/// "Hexproof from the chosen color", or "hexproof from each of its colors"
/// ([`Modification::HexproofFromOwnColors`]).
pub(in crate::render) fn hexproof_from_color(modification: Modification) -> &'static str {
    if let Modification::HexproofFromOwnColors = modification {
        "hexproof from each of its colors"
    } else {
        "hexproof from the chosen color"
    }
}

/// Whether the X that says how many targets `spec` may have is also what they get: "up to X target
/// creatures you control get +X/+X", which is said of them together.
pub(super) fn by_the_targets_x(spec: Option<&TargetSpec>, modifications: &[Modification]) -> bool {
    let most = spec.and_then(|spec| spec.up_to_amount);
    most.is_some()
        && modifications.iter().all(|m| {
            matches!(m, Modification::ModifyPtBy { power, toughness, .. }
                if Some(*power) == most && Some(*toughness) == most)
        })
}

/// What `predicate` says is gained, each keyword on its own so that a granted ability after
/// them continues one list: "gains reach, hexproof, and "[ability]"".
pub(super) fn gained_words(modification: Modification, predicate: &str, gain: &str) -> Vec<String> {
    let said = predicate.strip_prefix(gain).unwrap_or(predicate);
    if let Modification::AddKeywords(set) = modification {
        let each = keywords(set);
        if list(&each, "and") == said {
            return each;
        }
    }
    vec![said.to_owned()]
}

/// What [`Modification::LoseBandsWithOther`] takes away.
pub(in crate::render) const BANDS_WITH_OTHER: &str = "all \"bands with other\" abilities";

/// Appends a keyword, protection, or ward loss to a shared "lose ..." predicate in order,
/// returning whether `modification` was one of those losses.
pub(in crate::render) fn join_loss(
    modification: Modification,
    lose: &str,
    after_lose: &mut bool,
    removed: &mut Vec<String>,
    predicates: &mut Vec<String>,
) -> bool {
    let items = match modification {
        Modification::LoseKeywords(set) => keywords(set),
        Modification::LoseProtection => vec!["protection".to_owned()],
        Modification::LoseWard => vec!["ward".to_owned()],
        Modification::LoseLandwalk => vec!["all landwalk abilities".to_owned()],
        Modification::LoseBandsWithOther => vec![BANDS_WITH_OTHER.to_owned()],
        _ => return false,
    };
    if *after_lose && let Some(last) = predicates.last_mut() {
        removed.extend(items);
        *last = format!("{lose}{}", list(removed, "and"));
    } else {
        *removed = items;
        predicates.push(format!("{lose}{}", list(removed, "and")));
        *after_lose = true;
    }
    true
}
