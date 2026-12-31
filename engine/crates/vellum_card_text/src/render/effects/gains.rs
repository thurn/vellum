//! The words of instructions that add mana or sacrifice permanents.

use super::super::Ctx;
use crate::effect::{Effect, ManaGain, Objects};
use crate::filter::Filter;

impl Ctx {
    /// The clauses of an instruction that adds mana.
    pub(super) fn mana_clauses(&mut self, gain: ManaGain) -> Vec<String> {
        match gain {
            ManaGain::Choice { player, mana } => self.add_mana(player, mana),
            ManaGain::Product { player } => self.add_product(player),
            ManaGain::OfKind {
                player,
                kind,
                amount,
                spent_only,
            } => self.add_restricted_mana(player, kind, amount, spent_only),
            ManaGain::Kept {
                player,
                color,
                amount,
                until,
            } => self.add_mana_kept(player, color, amount, until),
            ManaGain::KeptRestricted {
                player,
                color,
                amount,
                until,
                spent_only,
            } => self.add_mana_kept_restricted(player, color, amount, until, spent_only),
            ManaGain::OfOneColor {
                player,
                amount,
                terms,
            } => self.add_mana_of_one_color(player, amount, terms),
            ManaGain::TwoColors(mana) => self.add_two_colors(mana),
            ManaGain::InAnyCombination { .. }
            | ManaGain::RestrictedCombination { .. }
            | ManaGain::KeptRestrictedCombination { .. } => {
                self.add_combination(Effect::Mana(gain))
            }
            ManaGain::InAnyCombinationOf(mana) => self.add_mana_in_colors_of(mana),
            ManaGain::KeptInColors(mana) => self.add_mana_kept_in_colors(mana),
        }
    }

    /// The clauses of an instruction to sacrifice `objects`.
    pub(super) fn sacrifice_clauses(&mut self, objects: Objects) -> Vec<String> {
        match objects {
            // "That creature's controller sacrifices it": a delayed ability's permanent may be
            // another player's, who sacrifices it. CR 701.21a: "To sacrifice a permanent, its
            // controller moves it from the battlefield directly to its owner's graveyard."
            Objects::Carried if self.carried_object() == Some(Objects::This) => {
                vec!["its controller sacrifices it".to_owned()]
            }
            Objects::Carried => {
                vec![format!(
                    "that {}'s controller sacrifices it",
                    self.carried_noun()
                )]
            }
            Objects::Other(&Objects::All {
                zone: crate::Zone::Battlefield,
                filter,
            }) => vec![self.each_sacrifices_others(filter)],
            Objects::Matching(&Objects::AttachedTo, Filter::Any) => {
                vec![self.host_controller_sacrifices()]
            }
            // Said of a permanent whoever controls it by then ([`crate::Ability::FLASH_SACRIFICE`]).
            Objects::Matching(&Objects::TriggeredOn, Filter::Any) => {
                vec!["its controller sacrifices it".to_owned()]
            }
            objects => {
                self.sacrificed_this = objects == Objects::This;
                vec![self.acts(("sacrifice", "sacrifices"), objects, "")]
            }
        }
    }
}
