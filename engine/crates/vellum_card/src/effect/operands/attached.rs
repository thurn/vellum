//! The operands of what names both players and permanents: who is dealt damage, and what a card
//! returns to the battlefield attached to.

use super::Operands;
use crate::effect::{Recipients, TransformedAttached};

impl Recipients {
    /// The players and the permanents it names.
    pub const fn operands(&self) -> Operands<'_> {
        match self {
            Recipients::Players(players) => Operands::of_players(players),
            Recipients::Permanents(objects) | Recipients::AttackedBy(objects) => {
                Operands::of_objects(objects)
            }
            Recipients::Both(players, objects) => Operands::of_players(players).objects(objects),
            Recipients::PlayersWho(players, condition) => Operands {
                condition: Some(condition),
                ..Operands::of_players(players)
            },
        }
    }
}

impl TransformedAttached {
    /// The cards, whose control they enter under, and the host.
    pub(super) const fn operands(&self) -> Operands<'_> {
        let host = self.to.operands();
        Operands {
            others: Some(&self.under),
            objects: Some(&self.cards),
            to: host.objects,
            ..host
        }
    }
}
