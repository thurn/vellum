//! "You and target opponent each draw two cards", and "you and that player each draw that
//! many cards".

use super::Ctx;
use crate::effect::{Amount, Effect, Players};

impl Ctx {
    /// "You and target opponent each draw two cards": the same number for both, more than one.
    pub(super) fn you_and_target_draw(&mut self, effects: &[Effect]) -> Option<String> {
        if let [
            Effect::Draw {
                player: Players::You,
                count: Amount::ThatMany,
            },
            Effect::Draw {
                player: Players::ThatPlayer,
                count: Amount::ThatMany,
            },
        ] = effects
        {
            let other = self.player(Players::ThatPlayer);
            return Some(format!("you and {other} each draw that many cards"));
        }
        let [
            Effect::Draw {
                player: Players::You,
                count: Amount::Fixed(yours),
            },
            Effect::Draw {
                player: other @ Players::Target(_),
                count: Amount::Fixed(theirs),
            },
            ..,
        ] = effects
        else {
            return None;
        };
        if yours != theirs || *yours < 2 {
            return None;
        }
        let other = self.player(*other);
        let cards = super::words::number(*yours);
        Some(format!("you and {other} each draw {cards} cards"))
    }
}
