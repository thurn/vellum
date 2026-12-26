//! What a rule has happen in other players' steps, the ban on targeting cards in graveyards, and a
//! rule change said in one sentence with the replacement that goes with it.

use super::super::Ctx;
use crate::continuous::Governed;
use crate::effect::{Effect, Players};

impl Ctx {
    /// "You may cast spells from your graveyard this turn, and if a card would be put into
    /// your graveyard from anywhere this turn, exile it instead": a rule change and the
    /// replacement that goes with it are one sentence.
    pub(in crate::render) fn change_and_replacement(
        &mut self,
        effects: &[Effect],
    ) -> Option<String> {
        if let Some(clause) = self.attacks_or_blocks(effects) {
            return Some(clause);
        }
        let [
            change @ Effect::ChangeRule { duration, .. },
            replacement @ Effect::ReplaceUntil {
                duration: replaced_for,
                ..
            },
        ] = effects
        else {
            return None;
        };
        let change = self.effect(change).join(" ");
        let mut replacement = self.effect(replacement).join(" ");
        // "Until your next turn, you may cast creature spells as though they had flash, and each
        // creature you control enters with ...": how long both last is said once.
        let prefix = self.duration_prefix(*duration);
        if duration == replaced_for
            && change.starts_with(&prefix)
            && let Some(rest) = replacement.strip_prefix(&prefix)
        {
            replacement = rest.to_owned();
        }
        Some(format!("{change}, and {replacement}"))
    }

    /// "Untap this artifact during each other player's untap step." and "You draw a card during
    /// each opponent's draw step."
    pub(super) fn in_others_steps(&mut self, what: Governed) -> String {
        if let Governed::DrawDuringDrawStepOf(players) = what {
            let whose = self.possessive(players);
            return format!("you draw a card during {whose} draw step");
        }
        let Governed::UntapDuringUntapStepOf { objects, players } = what else {
            unreachable!("a rule about other players' steps");
        };
        let whose = if players == Players::EachOpponent {
            "each other player's".to_owned()
        } else {
            self.possessive(players)
        };
        let objects = self.counted_objects(objects);
        format!("untap {objects} during {whose} untap step")
    }
}

/// "Cards in graveyards can't be the targets of spells or abilities.", with "your opponents control"
/// where it doesn't stop every player's.
pub(super) fn no_graveyard_targets(players: Players) -> String {
    let whose = if players == Players::EachPlayer {
        ""
    } else {
        " your opponents control"
    };
    format!("cards in graveyards can't be the targets of spells or abilities{whose}")
}
