//! What the terms of a cast permission add beside the offer itself.

use crate::effect::{Amount, CastTerms, Objects, Players};

/// How many spells a permission allows, where neither [`Ctx::one_from_among_them`] nor
/// [`Ctx::so_many_of_them`] says it. No card
/// says a limit so yet, so the words are Vellum's own.
pub(super) fn limited(terms: CastTerms) -> Option<String> {
    let most = super::words::number(terms.max_casts.filter(|_| !terms.played)?);
    Some(format!(
        "no more than {most} of those cards may be cast this way"
    ))
}

/// Whether the permission changes how a land or a permanent spell enters.
pub(super) fn entering_tapped(terms: CastTerms, several: bool) -> Option<String> {
    match (terms.permanents_tapped, terms.lands_tapped, several) {
        (true, _, false) => Some("if you do, it enters tapped".to_owned()),
        (true, _, true) => Some("each permanent played this way enters tapped".to_owned()),
        (false, true, _) => Some("each land played this way enters tapped".to_owned()),
        (false, false, _) => None,
    }
}

/// "Copy that card and you may cast the copy. That copy costs {2} less to cast", of the card a
/// trigger is about, where `terms` say nothing else.
pub(super) fn cheaper_copy(
    player: Players,
    card: Objects,
    terms: CastTerms,
    free_below: Option<Amount>,
) -> Option<Vec<String>> {
    let less = terms.costs_less;
    let said = player == Players::You
        && card == Objects::TriggeredOn
        && free_below.is_none()
        && less > 0
        && terms == CastTerms::PLAIN.costing_less(less);
    said.then(|| {
        vec![
            "copy that card and you may cast the copy".to_owned(),
            format!("that copy costs {{{less}}} less to cast"),
        ]
    })
}
