//! What the filters about a keyword's casts and cards say of a noun: "warped", "foretold",
//! "suspended" and "kicked", and "with foretell", "with warp", "with freerunning", "with
//! mutate", "with awaken" and "with a cycling ability".

use super::{Kind, Noun};
use crate::{CommanderKeyword, Filter};

/// Adds what `filter` says was done with a card or spell: "warped", "foretold", "suspended" or
/// "kicked".
pub(super) fn done(noun: &mut Noun, filter: Filter) {
    let adjective = if filter == Filter::Warped {
        "warped"
    } else if filter == Filter::Foretold {
        "foretold"
    } else if filter == Filter::Suspended {
        "suspended"
    } else {
        "kicked"
    };
    noun.adjectives.push(adjective.to_owned());
}

/// Adds "with foretell" to a card, and to a spell "that has foretell", as Niko Defies Destiny says
/// both. Freerunning, mutate, awaken and a cycling ability are said the same way, and warp only of cards. Cascade is "with cascade" of a spell too.
pub(super) fn has(noun: &mut Noun, filter: Filter, kind: Kind) {
    let keyword = if filter == Filter::HasWarp {
        "warp"
    } else if filter == Filter::HasForetell {
        "foretell"
    } else if filter == Filter::HasMutate {
        "mutate"
    } else if filter == Filter::HasCascade {
        "cascade"
    } else if filter == Filter::HasMadness {
        "madness"
    } else if filter == Filter::HasAwaken {
        "awaken"
    } else if filter == Filter::HasCycling {
        "a cycling ability"
    } else {
        "freerunning"
    };
    if kind == Kind::Spell && !matches!(filter, Filter::HasWarp | Filter::HasCascade) {
        noun.numbered_suffix(
            format!("that has {keyword}"),
            format!("that have {keyword}"),
        );
    } else {
        noun.suffix(format!("with {keyword}"));
    }
}

/// "With doctor's companion": a card that has this partner ability. The abilities that are no
/// partner ability have no wording a filter could use, since no card names them.
pub(super) fn partner_ability(keyword: CommanderKeyword) -> String {
    match keyword {
        CommanderKeyword::Partner => "with partner".to_owned(),
        CommanderKeyword::PartnerVariant(text) => format!("with partner\u{2014}{text}"),
        CommanderKeyword::PartnerWith(name) => format!("with partner with {name}"),
        CommanderKeyword::ChooseABackground => "with choose a Background".to_owned(),
        CommanderKeyword::DoctorsCompanion => "with doctor's companion".to_owned(),
        CommanderKeyword::FriendsForever => "with friends forever".to_owned(),
        CommanderKeyword::CanBeYourCommander => "that can be your commander".to_owned(),
        CommanderKeyword::Rulebreaker(_) => "with rulebreaker".to_owned(),
        CommanderKeyword::ChosenColor => "that is the chosen color".to_owned(),
        CommanderKeyword::TaxPaidInLife(_) => "whose tax is paid with life".to_owned(),
    }
}
