//! Destroying permanents and putting cards into graveyards.

use super::super::words::{list, with_article};
use super::super::zones::owners;
use super::Ctx;
use crate::ability::Ability;
use crate::characteristics::Types;
use crate::cost::{Cost, CostPart};
use crate::effect::{Amount, Effect, Objects, Players, Regeneration};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::mana::ManaCost;
use crate::trigger::Trigger;

/// What [`Regeneration::ForbiddenToCreatures`] says after the destruction.
const CREATURES_NOT_REGENERATED: &str = "creatures destroyed this way can't be regenerated";

impl Ctx {
    /// "Whenever a spell or ability an opponent controls causes you to discard cards, return those
    /// cards from your graveyard to your hand": the cards discarded together, but for any that a
    /// replacement effect sent elsewhere.
    pub(super) fn returns_those_discarded(&self, objects: Objects) -> Option<String> {
        let discarded = Objects::Matching(&Objects::TriggeredOn, Filter::InZone(Zone::Graveyard));
        let batch = |trigger: &Trigger| trigger.batched && trigger.event.is_discard();
        (objects == discarded && self.trigger.is_some_and(batch))
            .then(|| "return those cards from your graveyard to your hand".to_owned())
    }

    /// "Destroy target creature", with "It can't be regenerated" when no shield applies.
    pub(in crate::render) fn destroy(
        &mut self,
        objects: Objects,
        regeneration: Regeneration,
    ) -> Vec<String> {
        let destroy = Self::destroys_namesakes(objects)
            .unwrap_or_else(|| self.acts(("destroy", "destroys"), objects, ""));
        // "If a permanent's ability is countered this way, destroy that permanent."
        if objects == Objects::CounteredSources {
            return vec![format!(
                "if a permanent's ability is countered this way, {destroy}"
            )];
        }
        match regeneration {
            Regeneration::Allowed => vec![destroy],
            Regeneration::Forbidden => vec![destroy, self.not_regenerated(objects)],
            Regeneration::ForbiddenToCreatures => {
                vec![destroy, CREATURES_NOT_REGENERATED.to_owned()]
            }
        }
    }

    /// "It can't be regenerated", or "They can't be regenerated" after several
    /// ([CR 701.19c](https://yawgatog.com/resources/magic-rules/#R70119c)). An overload card's
    /// text serves both of its spells, so it names what was destroyed instead of using a
    /// pronoun that "each" would make wrong: "A creature destroyed this way can't be
    /// regenerated."
    fn not_regenerated(&mut self, objects: Objects) -> String {
        let overloaded = self.face.is_some_and(|face| {
            face.casting.iter().any(|option| {
                matches!(
                    option,
                    crate::CastingOption::Rewritten {
                        keyword: crate::RewritingKeyword::Overload,
                        ..
                    }
                )
            })
        });
        if overloaded
            && let Objects::Target(n) = objects
            && let Some(&spec) = self.targets.get(n.index())
        {
            let noun = self.target_noun(spec);
            return format!(
                "{} destroyed this way can't be regenerated",
                with_article(&noun)
            );
        }
        let they = if self.is_plural(objects) {
            "they"
        } else {
            "it"
        };
        format!("{they} can't be regenerated")
    }

    /// Damage counted from the exiled cards just put into a graveyard.
    pub(in crate::render) fn bury_then_damage(&self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::PutIntoGraveyard(Objects::ExiledWithThis),
            Effect::DealDamage {
                to: crate::Recipients::Players(Players::EachOpponent),
                amount:
                    Amount::Count(Objects::Matching(Objects::Those, Filter::InZone(Zone::Graveyard))),
            },
        ] = effects
        else {
            return None;
        };
        Some(vec![format!(
            "put them into their owner's graveyard, then {} deals that much damage to each opponent",
            self.this
        )])
    }

    /// "Put target card into its owner's graveyard".
    pub(in crate::render) fn put_into_graveyard(&mut self, objects: Objects) -> Vec<String> {
        // The token's "return the exiled card to its owner's graveyard" (Hofri Ghostforge).
        if objects == Objects::ExiledWithThis && self.links_what_it_exiles() {
            return vec!["return the exiled card to its owner's graveyard".to_owned()];
        }
        let to = if objects == Objects::Those && self.revealed_yours {
            "your graveyard".to_owned()
        } else {
            owners(self.is_plural(objects), "graveyard")
        };
        vec![self.acts(("put", "puts"), objects, &format!(" into {to}"))]
    }
}

impl Ctx {
    /// "Destroy all enchantments or all nonwhite enchantments", or "Destroy all lands or all
    /// creatures. Creatures destroyed this way can't be regenerated.":
    /// the verb and what forbids regeneration are said once for all of the choices.
    pub(in crate::render) fn destroys_either(&mut self, options: &[Effect]) -> Option<Vec<String>> {
        let &Effect::Destroy {
            regeneration: said, ..
        } = options.first()?
        else {
            return None;
        };
        let mut groups = Vec::new();
        let mut each = Vec::new();
        for option in options {
            let &Effect::Destroy {
                objects,
                regeneration,
            } = option
            else {
                return None;
            };
            if regeneration != said {
                return None;
            }
            groups.push(self.objects(objects));
            each.push(objects);
        }
        let destroy = format!("destroy {}", list(&groups, "or"));
        match said {
            Regeneration::Allowed => Some(vec![destroy]),
            Regeneration::ForbiddenToCreatures => {
                Some(vec![destroy, CREATURES_NOT_REGENERATED.to_owned()])
            }
            Regeneration::Forbidden => {
                // "For each creature that died this way" reads what was destroyed.
                // Only when every choice destroys the same kind of permanent.
                let mut kinds = Vec::new();
                for objects in each {
                    self.note_destroyed(objects);
                    let kind = self.destroyed_this_way.take();
                    kinds.push(kind.map(|k| k.rsplit(' ').next().unwrap_or_default().to_owned()));
                }
                kinds.dedup();
                if let [Some(kind)] = &kinds[..] {
                    self.destroyed_this_way = Some(kind.clone());
                }
                Some(vec![destroy, "they can't be regenerated".to_owned()])
            }
        }
    }

    /// "Choose any number of target creatures with equal toughness. Destroy the chosen
    /// creatures.": targets that are compared with each other are named before the verb.
    pub(in crate::render) fn destroy_compared(&mut self, objects: Objects) -> Option<Vec<String>> {
        let Objects::Target(index) = objects else {
            return None;
        };
        let spec = *self.targets.get(index.index())?;
        spec.same_value?;
        let chosen = self.objects(objects);
        let noun = if spec.filter == Filter::Types(Types::CREATURE) {
            "creatures"
        } else {
            "permanents"
        };
        Some(vec![
            format!("choose {chosen}"),
            format!("destroy the chosen {noun}"),
        ])
    }

    /// A permission to cast from a graveyard for a cost beside the spell's others: a permanent's
    /// for one spell each turn, or one the card itself was granted.
    pub(in crate::render) fn paid_graveyard_cast(&mut self, ability: &Ability) -> Option<String> {
        if let Some(parts) = ability.cast_this_from_graveyard() {
            return Some(self.cast_this_from_graveyard(parts));
        }
        let terms = ability.graveyard_cast_terms()?;
        Some(self.cast_from_graveyard_each_turn_paying(terms))
    }

    /// "You may cast this card from your graveyard by paying 2 life in addition to paying its other
    /// costs" ([`Ability::cast_this_from_graveyard_paying`]).
    fn cast_this_from_graveyard(&mut self, parts: &'static [CostPart]) -> String {
        let paying = self.cost_gerunds(Cost::of(ManaCost::NONE, parts));
        format!(
            "you may cast this card from your graveyard by {} in addition to paying its other costs",
            list(&paying, "and")
        )
    }
}
