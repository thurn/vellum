//! The words of the triggers on a permanent tapped for mana and on its mana abilities resolving.

use super::super::Ctx;
use super::super::filters::Kind;
use crate::effect::Players;
use crate::trigger::{Subject, Trigger};

impl Ctx {
    /// "Whenever you tap a land for mana" ([`crate::TriggerEvent::TappedForMana`]), where
    /// `player_taps` is "you tap", or "whenever enchanted land is tapped for mana".
    pub(super) fn tapped_for_mana_text(&mut self, trigger: &Trigger, player_taps: &str) -> String {
        let what = self.mana_source(trigger);
        if matches!(trigger.subject, Subject::AttachedTo) && trigger.whose == Players::EachPlayer {
            format!("whenever {what} is tapped for mana")
        } else {
            format!("whenever {player_taps} {what} for mana")
        }
    }

    /// "Whenever a mana ability of this creature resolves"
    /// ([`crate::TriggerEvent::ManaAbilityResolves`]).
    pub(super) fn mana_ability_resolves_text(&mut self, trigger: &Trigger) -> String {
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
            Subject::A(filter) | Subject::ThisOr(filter) if trigger.whose == Players::You => {
                (self.noun_without_you(filter, kind))
                    .unwrap_or_else(|| self.noun(filter, kind))
                    .indefinite(kind)
            }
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
