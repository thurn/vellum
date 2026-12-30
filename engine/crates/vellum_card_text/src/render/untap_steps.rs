//! Permanents that stay tapped through a player's next untap step, by their types, and those that
//! return to their owners' hands in it.

use super::{Ctx, words};
use crate::Types;
use crate::effect::{Objects, Players};

impl Ctx {
    /// "Artifacts and creatures that player controls don't untap during that player's next untap
    /// step" ([`crate::effect::NextTime::KeepTapped`]).
    pub(super) fn keeps_tapped(&mut self, player: Players, types: Types) -> String {
        let kinds: Vec<String> = words::types(types)
            .iter()
            .map(|kind| words::plural(kind))
            .collect();
        let who = self.player(player);
        let control = if player == Players::You {
            "control"
        } else {
            "controls"
        };
        let whose = match player {
            Players::You => "your",
            // "Creatures that player controls don't untap during the player's next".
            Players::ClashOpponent => "the player's",
            _ => "that player's",
        };
        format!(
            "{} {who} {control} don't untap during {whose} next untap step",
            kinds.join(" and ")
        )
    }

    /// "Creatures don't untap during target player's next untap step"
    /// ([`crate::effect::NextTime::KeepAllTapped`]).
    pub(super) fn keeps_all_tapped(&mut self, player: Players, types: Types) -> String {
        let kinds: Vec<String> = words::types(types)
            .iter()
            .map(|kind| words::plural(kind))
            .collect();
        let whose = if player == Players::You {
            "your".to_owned()
        } else {
            words::possessive(&self.player(player))
        };
        format!(
            "{} don't untap during {whose} next untap step",
            kinds.join(" and ")
        )
    }

    /// "During your next untap step, as you untap your permanents, return this land to its owner's
    /// hand" ([`crate::effect::NextTime::ReturnAsYouUntap`]).
    pub(super) fn returns_as_you_untap(&mut self, objects: Objects) -> String {
        let returned = self
            .effect_clauses(&crate::Effect::ReturnToHand(objects))
            .join(", ");
        format!("during your next untap step, as you untap your permanents, {returned}")
    }
}
