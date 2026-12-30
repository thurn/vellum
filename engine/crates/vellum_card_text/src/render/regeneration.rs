//! What follows as a regeneration shield is used ([`crate::Effect::RegenerateThen`]).

use super::{Ctx, words};
use crate::effect::Objects;
use crate::index::AbilityIx;
use crate::{Behavior, Effect, Modification};

impl Ctx {
    /// "Regenerate this creature. When it regenerates this way, put a +1/+1 counter on it", or
    /// "Regenerate target creature. You gain control of that creature if it regenerates this way".
    pub(super) fn regenerates_then(&mut self, objects: Objects, then: AbilityIx) -> Vec<String> {
        let mut said = self.effect_clauses(&Effect::Regenerate(objects));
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
