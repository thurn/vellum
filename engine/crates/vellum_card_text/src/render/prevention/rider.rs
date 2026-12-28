//! What a shield does right after it prevents damage: "if damage is prevented this way, you may
//! have this deal that much damage to target creature".

use super::super::words;
use super::{Amount, Ctx, Objects, Prevention, Recipients};
use crate::index::AbilityIx;

impl Ctx {
    /// What an [`crate::Effect::PreventDamage`] says after what it prevents, if anything.
    pub(in crate::render) fn after_preventing(
        &mut self,
        prevention: Prevention,
        then: Option<AbilityIx>,
    ) -> Vec<String> {
        if prevention == Prevention::NextTimeDealtBack {
            return vec![format!(
                "if damage is prevented this way, {} deals that much damage to that source's \
                 controller",
                self.this_word()
            )];
        }
        then.map_or_else(Vec::new, |then| self.when_prevented(then))
    }

    /// "When damage is prevented this way, this deals that much damage to that source's
    /// controller", after a shield whose `then` is `ability`.
    pub(in crate::render) fn when_prevented(&mut self, ability: AbilityIx) -> Vec<String> {
        // "If damage is prevented this way, create that many ... tokens".
        let rider = self
            .face
            .and_then(|face| face.abilities.get(ability.index()))
            .filter(|rider| rider.replacement() == Some(&crate::Replacement::IF_PREVENTED));
        if let Some(rider) = rider {
            if matches!(
                rider.body(),
                crate::Behavior::Data(crate::Effect::May {
                    effect: crate::Effect::DealDamage {
                        to: Recipients::Permanents(Objects::Carried),
                        amount: Amount::Carried
                    },
                    ..
                })
            ) {
                let target = self
                    .target(crate::SpecIx::new(0))
                    .unwrap_or_else(|| "target creature".to_owned());
                return vec![format!(
                    "if damage is prevented this way, you may have {} deal that much damage to {target}",
                    self.this_word()
                )];
            }
            if let crate::Behavior::Data(crate::Effect::GainLife {
                player: crate::Players::You,
                amount: Amount::Carried,
            }) = rider.body()
            {
                return vec!["you gain life equal to the damage prevented this way".to_owned()];
            }
            if let crate::Behavior::Data(crate::Effect::AddCounters {
                objects: Objects::Carried,
                kind,
                count: Amount::Carried,
            }) = rider.body()
            {
                let counter = words::with_article(&format!("{} counter", kind.name()));
                return vec![format!(
                    "for each 1 damage prevented this way, put {counter} on that creature"
                )];
            }
            let mut clauses = self.body(rider.body());
            let this = self.this_word();
            if let Some(first) = clauses.first_mut() {
                // A card's own name keeps its capital: "[this spell] deals that much damage".
                let said = if first.starts_with(&this) {
                    first.clone()
                } else {
                    words::uncapitalized(first)
                };
                *first = format!("if damage is prevented this way, {said}");
            }
            return clauses;
        }
        let saved = self.that_player.replace("that source's controller");
        let clauses = self.reflexive_led("damage is prevented this way", ability, false);
        self.that_player = saved;
        clauses
    }
}
