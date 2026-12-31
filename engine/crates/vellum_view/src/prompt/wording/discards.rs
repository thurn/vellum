//! The words of a discard: how many cards, and what the effect that asks says about them.

use vellum_engine::card::{Part, Place, Prompt};
use vellum_messages::Msg;

use super::said::{Said, named};
use super::{Does, Holes};

impl Holes<'_> {
    /// The words of a decision whose purpose is [`vellum_engine::card::Purpose::Discard`].
    pub(super) fn discards(&self, prompt: &Prompt) -> Said {
        let Prompt {
            part,
            most,
            count,
            places: [to, _],
            ..
        } = *prompt;
        // Where a count of no cards or one is worded as one.
        let one = i64::from(most.max(1));
        let most = i64::from(most);
        let what = self.what;
        match to {
            // "Unless they put a card ... on top of their library" may be declined.
            Place::Top if part == Part::Whether => {
                Said::picks(Msg::prompt_put_on_top_title()).declining()
            }
            Place::Top => Said::picks(Msg::prompt_put_on_top_title()),
            // The discard a permanent makes as it enters, ended by Submit 0.
            _ if prompt.discards_any_number() => Said::picks(named(
                what,
                |what| Msg::prompt_any_number_discard(what),
                Msg::prompt_any_number_discard_unnamed(),
            )),
            _ if count != 0 => Said::picks(Msg::prompt_discard_up_to_title(most)).declining(),
            // Fold the yes-or-no question into a hand pick with Decline and Submit 0.
            // A discard with no filter reads "Discard a card?" (3sEoP_s4DQE 35:54.2,
            // IEXcjBn3BXk 45:46.0). A cost to enter names its filter.
            _ if part == Part::Whether => Said::picks(what.filter(|_| most <= 1).map_or_else(
                || Msg::prompt_discard_whether_unnamed(most),
                Msg::prompt_discard_whether,
            ))
            .declining(),
            // Connive's discard says what a nonland card gets (`_IBqPx0gcag 7:59.5`).
            _ if self.does == Does::Connive => Said::picks(Msg::prompt_discard_connive(one)),
            // Recruit's discard says what a nonland card creates, as connive's does.
            _ if self.does == Does::Recruit => Said::picks(Msg::prompt_discard_recruit()),
            // A cost that names its cards, retrace's "Discard a land card." (`IEXcjBn3BXk 32:07.5`).
            _ if part == Part::Pick && most <= 1 && what.is_some() => Said::picks(named(
                what,
                |what| Msg::prompt_discard_named(what),
                Msg::prompt_discard_title(one),
            )),
            // "Discard two cards unless you discard an artifact card": one of those the
            // filter names alone, or the cards the effect discards.
            _ if part == Part::Instead => Said::picks(named(
                what,
                |what| Msg::prompt_discard_instead(what, most),
                Msg::prompt_discard_title(one),
            )),
            _ => Said::picks(Msg::prompt_discard_title(one)),
        }
    }
}
