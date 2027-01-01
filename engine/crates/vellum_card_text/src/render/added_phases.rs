//! Rendering for emblem text and additional phases.

use super::Ctx;
use crate::CardDef;
use crate::ids::TurnPhase;

pub(super) fn additional_phases(after: TurnPhase, phases: &[TurnPhase]) -> Vec<String> {
    if phases.is_empty() {
        return Vec::new();
    }
    let added = followed_by(phases);
    let this = match after {
        TurnPhase::Combat => String::new(),
        TurnPhase::Beginning | TurnPhase::Main | TurnPhase::Ending => format!("{} ", name(after)),
    };
    // "There are two additional combat phases", which no other phase comes between.
    if let [first, second, rest @ ..] = phases
        && first == second
        && rest.iter().all(|phase| phase == first)
        && let Ok(n) = u8::try_from(phases.len())
    {
        let (n, name) = (super::words::number(n), name(*first));
        return vec![format!(
            "after this {this}phase, there are {n} additional {name} phases"
        )];
    }
    vec![format!("after this {this}phase, there is {added}")]
}

/// "After the second main phase this turn, there is an additional combat phase followed by an
/// additional main phase" ([`crate::TurnEffect::PhasesAfterSecondMain`]).
pub(super) fn after_second_main(phases: &[TurnPhase]) -> Vec<String> {
    vec![format!(
        "after the second main phase this turn, there is {}",
        followed_by(phases)
    )]
}

/// "After the first combat phase this turn, there's an additional combat phase"
/// ([`crate::CombatEffect::PhasesAfterFirst`]).
pub(super) fn after_first_combat(phases: &[TurnPhase]) -> Vec<String> {
    vec![format!(
        "after the first combat phase this turn, there's {}",
        followed_by(phases)
    )]
}

/// "An additional combat phase followed by an additional main phase".
fn followed_by(phases: &[TurnPhase]) -> String {
    phases
        .iter()
        .map(|&phase| format!("an additional {} phase", name(phase)))
        .collect::<Vec<_>>()
        .join(" followed by ")
}

pub(super) fn name(phase: TurnPhase) -> &'static str {
    match phase {
        TurnPhase::Beginning => "beginning",
        TurnPhase::Main => "main",
        TurnPhase::Combat => "combat",
        TurnPhase::Ending => "ending",
    }
}

/// The text of an emblem's abilities, as the quoted text of "an emblem with "..."".
///
/// An emblem that lets cards "exiled with this" be played speaks of `giver`, the permanent whose
/// ability gives it, and any other calls itself "this emblem".
pub(super) fn emblem_text(emblem: &'static CardDef, giver: &str) -> String {
    let Some(face) = emblem.faces.first() else {
        return String::new();
    };
    let of_giver = (face.abilities.iter()).any(|ability| {
        (ability.rule())
            .is_some_and(|rule| matches!(rule.what, crate::Governed::PlayExiledWithThis))
    });
    let mut ctx = Ctx::of_face(face, if of_giver { giver } else { "this emblem" });
    let mut sentences: Vec<String> = Vec::new();
    let mut previous = None;
    // A delayed ability is said where the ability that makes it is.
    for ability in (face.abilities.iter()).filter(|ability| super::card::printed(ability)) {
        let shared = previous.filter(|_| ability.shares_paragraph());
        match (
            shared.and_then(|before| ctx.two_layers(before, ability)),
            sentences.last_mut(),
        ) {
            (Some(both), Some(last)) => *last = both,
            _ => sentences.push(ctx.paragraph(ability)),
        }
        previous = Some(ability);
    }
    sentences.join(" ")
}
