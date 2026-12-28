//! Which kinds of rule change say what untaps, in an untap step or at all (see CR 502.3).
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{Governed, Objects, Players, RuleChange, When};

use super::super::{RuleKind, Unchecked, of_a_permanent, of_a_permanent_or_the_chosen_type};

/// The kind of `rule`, a change to which permanents untap.
pub(super) fn of(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
    let for_controller = |kind| {
        matches!(rule.players, Players::You)
            .then_some(kind)
            .ok_or(Unchecked::Players)
    };
    let for_players = |kind| {
        matches!(
            rule.players,
            Players::You | Players::EachOpponent | Players::EachPlayer
        )
        .then_some(kind)
        .ok_or(Unchecked::Players)
    };
    match (rule.what, rule.when) {
        // "This creature doesn't untap during your untap step" as a static ability, and "That
        // creature doesn't untap during its controller's untap step for as long as ..." as a
        // resolved effect on each permanent it names.
        // "Islands don't untap during their controllers' untap steps" is read of each permanent as
        // the step begins, with the type the permanent that says it chose.
        (what @ Governed::UntapInUntapStep(_), When::Never) => {
            if (what.group()).is_some_and(|group| !of_a_permanent_or_the_chosen_type(group.filter))
            {
                return Err(Unchecked::Filter);
            }
            for_controller(RuleKind::StaysTapped)
        }
        // "You may choose not to untap this artifact during your untap step": the active player
        // chooses for the permanents they control (see CR 502.3), so the change is asked of the
        // permanent itself, and is for "you" or for nobody.
        (Governed::UntapInUntapStep(Objects::This), When::Optionally) => {
            for_controller(RuleKind::MayStayTapped)
        }
        // "Players can't untap more than one nonbasic land during their untap steps": the filter
        // is of permanents on the battlefield, read for the controller of the one that says it.
        (Governed::UntapAtMost { permanents, limit }, When::Never) if limit > 0 => {
            if !of_a_permanent(permanents) {
                return Err(Unchecked::Filter);
            }
            for_players(RuleKind::UntapLimit)
        }
        // "Each player chooses artifact, creature, or land during their untap step."
        (Governed::UntapOnlyChosenType([_, _, ..]), When::AsUsual) => {
            for_players(RuleKind::UntapsOneType)
        }
        // "Enchanted creature ... can't become untapped", and "That creature can't become untapped
        // for as long as ..." as a resolved effect: asked as it would untap.
        (
            Governed::CantUntap(
                Objects::This | Objects::AttachedTo | Objects::Target(_) | Objects::Those,
            ),
            When::AsUsual,
        ) => for_controller(RuleKind::CantUntap),
        _ => Err(Unchecked::Rule),
    }
}
