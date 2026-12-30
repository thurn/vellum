//! Conditions about who attacked "you", and about the life of one opponent beside another's.

use crate::{Condition, Players};

use super::Ctx;
use super::tally_phrases::happened_phrase;
use crate::{Amount, Comparison};

/// "Creatures can't attack a player unless that player [did this] or [did that] during their last
/// turn", of what the defending player did, each a tally that happened at least once over the same
/// time. None of any other conditions.
pub(in crate::render) fn unattackable_unless(deeds: &[Condition]) -> Option<String> {
    let mut said = Vec::new();
    let mut when = None;
    for deed in deeds {
        let Condition::Compare(
            Amount::Tally(Players::DefendingPlayer, tally, span),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ) = *deed
        else {
            return None;
        };
        if *when.get_or_insert(span) != span {
            return None;
        }
        let phrase = happened_phrase("", false, tally, span);
        let time = crate::render::amounts::span_words(span);
        said.push(phrase.trim().strip_suffix(time)?.trim_end().to_owned());
    }
    let time = crate::render::amounts::span_words(when?);
    Some(format!(
        "creatures can't attack a player unless that player {} {time}",
        said.join(" or ")
    ))
}

impl Ctx {
    /// "A player attacked you during their last turn" ([`Condition::AttackedYouLastTurn`]), "none of
    /// those creatures attacked you" of the attackers a trigger counted
    /// ([`Condition::AttackedYouThisCombat`]), and "that opponent has more life than another of your
    /// opponents" ([`Condition::HigherLifeThanAnotherOpponent`]).
    pub(super) fn of_opponents(&mut self, condition: Condition, holds: bool) -> String {
        match condition {
            Condition::AttackedYouLastTurn(players) => {
                let who = match (players, holds) {
                    (Players::EachPlayer, true) => "a player".to_owned(),
                    (Players::EachPlayer, false) => "no player".to_owned(),
                    (Players::EachOpponent, true) => "an opponent".to_owned(),
                    (Players::EachOpponent, false) => "no opponent".to_owned(),
                    (_, true) => self.player(players),
                    (_, false) => format!("none of {}", self.player(players)),
                };
                format!("{who} attacked you during their last turn")
            }
            Condition::AttackedYouThisCombat(_) if holds => {
                "any of those creatures attacked you".to_owned()
            }
            Condition::AttackedYouThisCombat(_) => {
                "none of those creatures attacked you".to_owned()
            }
            Condition::HigherLifeThanAnotherOpponent(players) => {
                let who = if players == Players::ThatPlayer {
                    "that opponent".to_owned()
                } else {
                    self.player(players)
                };
                let verb = if holds { "has" } else { "doesn't have" };
                format!("{who} {verb} more life than another of your opponents")
            }
            other => unreachable!("{other:?} is said elsewhere"),
        }
    }
}
