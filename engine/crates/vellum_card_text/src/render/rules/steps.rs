//! What a rule has happen in other players' steps, and the ban on targeting cards in graveyards.

use super::super::Ctx;
use crate::continuous::Governed;
use crate::effect::Players;

impl Ctx {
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
