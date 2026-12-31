//! What follows as a regeneration shield is used ([`crate::Effect::RegenerateThen`]).

use super::{Ctx, words};
use crate::effect::{Objects, Players};
use crate::{Behavior, Effect, Modification, RegenerateThen};

impl Ctx {
    /// "Regenerate this creature. When it regenerates this way, put a +1/+1 counter on it", or
    /// "Regenerate target creature. You gain control of that creature if it regenerates this way".
    ///
    /// A `player` whom the shield keeps for that ability is chosen first: "Choose target opponent.
    /// Regenerate this creature. When it regenerates this way, that player may draw a card".
    pub(super) fn regenerates_then(
        &mut self,
        RegenerateThen {
            objects,
            then,
            player,
        }: RegenerateThen,
    ) -> Vec<String> {
        let mut said = self.effect_clauses(&Effect::Regenerate(objects));
        // An instruction before this one already chose any other player.
        if let Some(player @ Players::Target(_)) = player {
            said.insert(0, format!("choose {}", self.player(player)));
        }
        let rider = (self.face).and_then(|face| face.abilities.get(then.index()));
        match rider {
            // "You" is said of the player, who is not the creature's controller.
            Some(rider)
                if matches!(
                    rider.body(),
                    Behavior::Data(Effect::Modify {
                        objects: Objects::Carried,
                        modifications: [Modification::Control],
                        ..
                    })
                ) =>
            {
                said.push(
                    "you gain control of that creature if it regenerates this way".to_owned(),
                );
            }
            Some(rider) if rider.trigger().is_none() => {
                let does = self.body(rider.body()).join(" and ");
                let does = words::uncapitalized(&does);
                said.push(format!("{does} if it regenerates this way"));
            }
            _ => said.extend(self.reflexive_led("it regenerates this way", then, true)),
        }
        said
    }
}
