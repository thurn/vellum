//! The wording of discard triggers: "whenever you discard a card", "whenever an opponent discards
//! a land card", "when you discard this card".

use super::Ctx;
use super::filters::Kind;
use crate::effect::Players;
use crate::filter::Filter;
use crate::trigger::{Subject, Trigger};

impl Ctx {
    /// [`crate::TriggerEvent::Discards`], where `discard` says who does: "you discard".
    pub(super) fn discards_text(&mut self, trigger: &Trigger, discard: &str) -> String {
        if trigger.batched {
            // "Whenever one or more players discard one or more cards": one event for all of
            // them (CR 603.2c).
            return if trigger.whose == Players::EachPlayer
                && matches!(trigger.subject, Subject::A(Filter::Any))
            {
                "whenever one or more players discard one or more cards".to_owned()
            } else {
                format!("whenever {discard} one or more cards")
            };
        }
        let kind = Kind::Card(None);
        let card = match trigger.subject {
            // A card is discarded once.
            Subject::This => return format!("when {discard} this card"),
            Subject::Another(filter) => {
                format!("another {}", self.noun(filter, kind).singular(kind))
            }
            // "Whenever an opponent discards a land card".
            Subject::A(filter) if filter != Filter::Any => self.noun(filter, kind).indefinite(kind),
            Subject::AttachedTo
            | Subject::Carried(_)
            | Subject::AttackingYouOrYourPlaneswalkers
            | Subject::ThisOr(_)
            | Subject::A(_) => "a card".to_owned(),
        };
        format!("whenever {discard} {card}")
    }
}
