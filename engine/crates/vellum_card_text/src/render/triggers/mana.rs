//! The words of the triggers on mana ([`ManaEvent`]): spent, or made by a permanent.

use super::super::Ctx;
use super::super::acts;
use super::super::filters::Kind;
use super::super::words::number;
use crate::Filter;
use crate::effect::Players;
use crate::trigger::{ManaEvent, Subject, Trigger};

/// "Whenever you activate an ability that isn't a mana ability by spending four or more mana to
/// activate it", or of a delayed ability "when you next activate an ability that isn't a mana ability
/// this turn by spending four or more mana to activate it" ([`ManaEvent::ActivatesSpending`]).
fn activates_spending_text(trigger: &Trigger, n: u8, who: &str, third: bool) -> String {
    let next = trigger.delayed && trigger.until.is_none();
    let (when, next) = if next {
        ("when", " next")
    } else {
        ("whenever", "")
    };
    let activate = if third { "activates" } else { "activate" };
    let this_turn = if trigger.this_turn { " this turn" } else { "" };
    let n = number(n);
    format!(
        "{when} {who}{next} {activate} an ability that isn't a mana ability{this_turn} by spending \
         {n} or more mana to activate it"
    )
}

impl Ctx {
    /// When a trigger on `event` triggers. `who` is the player, with whether they take a verb in the
    /// third person, and `player_taps` is "you tap".
    pub(super) fn mana_event_text(
        &mut self,
        trigger: &Trigger,
        event: ManaEvent,
        (who, third): (&str, bool),
        player_taps: &str,
    ) -> String {
        match event {
            ManaEvent::Expends(n) => acts::expends_trigger_text(n, who, third),
            ManaEvent::PaidFromSubtype(subtype) => {
                acts::paid_from_trigger_text(subtype, who, third)
            }
            ManaEvent::ActivatesSpending(n) => activates_spending_text(trigger, n, who, third),
            ManaEvent::TappedForMana => self.tapped_for_mana_text(trigger, player_taps),
            ManaEvent::AbilityResolves => self.mana_ability_resolves_text(trigger),
        }
    }

    /// "Whenever you tap a land for mana" ([`crate::ManaEvent::TappedForMana`]), where
    /// `player_taps` is "you tap", or "whenever enchanted land is tapped for mana" and "whenever a land
    /// an opponent controls is tapped for mana".
    fn tapped_for_mana_text(&mut self, trigger: &Trigger, player_taps: &str) -> String {
        let what = self.mana_source(trigger);
        // "A land an opponent controls" says whose it is, whoever taps it.
        let owned = matches!(trigger.subject, Subject::A(Filter::All(parts))
            if parts.iter().any(|part| matches!(part, Filter::Whose(_))));
        if (matches!(trigger.subject, Subject::AttachedTo) || owned)
            && trigger.whose == Players::EachPlayer
        {
            format!("whenever {what} is tapped for mana")
        } else {
            format!("whenever {player_taps} {what} for mana")
        }
    }

    /// "Whenever a mana ability of this creature resolves"
    /// ([`crate::ManaEvent::AbilityResolves`]).
    fn mana_ability_resolves_text(&mut self, trigger: &Trigger) -> String {
        format!(
            "whenever a mana ability of {} resolves",
            self.mana_source(trigger)
        )
    }

    /// The permanent that makes the mana.
    fn mana_source(&mut self, trigger: &Trigger) -> String {
        let kind = Kind::Permanent;
        match trigger.subject {
            Subject::This => self.this.clone(),
            Subject::AttachedTo => self.attached_to(),
            Subject::Carried(filter) => format!("that {}", self.noun(filter, kind).singular(kind)),
            // "Whenever you tap a land for mana": what you tap is yours.
            Subject::A(filter) | Subject::ThisOr(filter) if trigger.whose == Players::You => (self
                .noun_without_you(filter, kind))
            .unwrap_or_else(|| self.noun(filter, kind))
            .indefinite(kind),
            Subject::A(filter) | Subject::ThisOr(filter) => {
                self.noun(filter, kind).indefinite(kind)
            }
            Subject::Another(filter) => {
                format!("another {}", self.noun(filter, kind).singular(kind))
            }
            Subject::AttackingYouOrYourPlaneswalkers => "a permanent".to_owned(),
        }
    }
}
