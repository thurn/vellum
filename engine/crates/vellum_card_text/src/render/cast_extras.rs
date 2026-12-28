//! What the terms of a cast permission add beside the offer itself.

use super::Ctx;
use crate::Duration;
use crate::effect::{Amount, CastTerms, Condition, Objects, Players};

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

impl Ctx {
    /// "During any turn you attacked with a commander, you may play that card", of a permission that
    /// asks for something done that turn. It lasts as long as the card stays exiled, which the text
    /// leaves to be read.
    pub(super) fn permit_during_turn(
        &mut self,
        player: Players,
        cards: Objects,
        terms: CastTerms,
    ) -> Option<Vec<String>> {
        let Some(
            &condition @ (Condition::PutCounterThisTurn(..)
            | Condition::AttackedWith(..)
            | Condition::AttackedWithThis(_)),
        ) = terms.only_if
        else {
            return None;
        };
        let condition = self.condition(condition);
        let turn = condition.strip_suffix(" this turn").unwrap_or(&condition);
        let plain = CastTerms {
            only_if: None,
            worded_this_turn: true,
            ..terms
        };
        let mut clauses = self.permit_cast(player, cards, Duration::EndOfTurn, plain);
        clauses[0] = format!(
            "during any turn {turn}, {}",
            clauses[0].replacen(" this turn", "", 1)
        );
        Some(clauses)
    }
}
