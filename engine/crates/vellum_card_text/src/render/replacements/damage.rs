//! The templates of replacement effects of damage: more of it, less of it, something else instead of
//! it, or another recipient.

use super::super::words::with_article;
use super::super::{Ctx, prevention};
use crate::continuous::{Replaced, Rewrite};

impl Ctx {
    /// The clauses of a replacement of damage, such as "if a source would deal damage to you, prevent
    /// 1 of that damage", or `None` for a pair that this doesn't word.
    #[allow(
        clippy::too_many_lines,
        reason = "one arm per pair of event and rewrite"
    )]
    pub(super) fn damage_replaced(
        &mut self,
        this: &str,
        replaces: Replaced,
        rewrite: Rewrite,
    ) -> Option<Vec<String>> {
        Some(match (replaces, rewrite) {
            (Replaced::Damage(matching), Rewrite::Multiply(n)) => {
                vec![self.doubles_all_damage(*matching, n).unwrap_or_else(|| {
                    self.replaced_damage(*matching, prevention::Dealt::Times(n))
                })]
            }
            (Replaced::Damage(matching), Rewrite::Plus(n)) => {
                vec![self.replaced_damage(*matching, prevention::Dealt::Plus(n))]
            }
            (Replaced::Damage(matching), Rewrite::Minus(n)) => {
                vec![self.replaced_damage(*matching, prevention::Dealt::Less(n))]
            }
            (Replaced::Damage(matching), Rewrite::PlusAmount(amount)) => {
                vec![self.replaced_damage(*matching, prevention::Dealt::PlusAmount(*amount))]
            }
            (Replaced::Damage(matching), Rewrite::AtLeast(amount)) => {
                vec![self.replaced_damage(*matching, prevention::Dealt::AtLeast(*amount))]
            }
            (Replaced::Damage(matching), Rewrite::PreventAll) => vec![self.prevented(*matching)],
            (Replaced::Damage(matching), Rewrite::Prevent(n)) => {
                vec![self.replaced_damage(*matching, prevention::Dealt::Prevented(n))]
            }
            (Replaced::Damage(matching), rewrite) if rewrite.prevents_counted() => {
                vec![self.counted_prevention(*matching, rewrite)]
            }
            (Replaced::Damage(matching), Rewrite::PreventAllBut(n)) => {
                vec![self.replaced_damage(*matching, prevention::Dealt::AllButPrevented(n))]
            }
            (Replaced::Damage(matching), Rewrite::PreventAllIfAtMost(n)) => {
                vec![self.prevented_up_to(*matching, n)]
            }
            (Replaced::Damage(matching), Rewrite::AtMost(n)) => {
                vec![self.limited_damage(*matching, n)]
            }
            (Replaced::Damage(matching), Rewrite::PreventAllIfSharesColor) => {
                vec![self.prevented_sharing_color(*matching)]
            }
            (Replaced::Damage(matching), Rewrite::DealtToSourceController) => {
                vec![self.redirected_to_source_controller(*matching)]
            }
            (Replaced::Damage(matching), Rewrite::PreventHalfRoundedUp) => {
                vec![self.half_prevented(*matching)]
            }
            (Replaced::Damage(matching), Rewrite::PreventAndExileFromGraveyard) => {
                self.prevented_to_exile_from_graveyard(*matching)
            }
            (Replaced::Damage(matching), Rewrite::ExileGraveyardOrLose) => {
                self.exiled_from_graveyard_or_lost(*matching)
            }
            (Replaced::Damage(matching), _)
                if let Some(clauses) = self.prevented_and_then(*matching, rewrite) =>
            {
                clauses
            }
            (Replaced::Damage(matching), Rewrite::InsteadDamagedPlayerMills) => {
                vec![self.damaged_player_mills(*matching)]
            }
            (Replaced::Damage(matching), Rewrite::InsteadDamagedPlayerExiles) => {
                vec![self.damaged_player_exiles(*matching)]
            }
            (Replaced::Damage(matching), Rewrite::PreventAndBothDrawHalf) => {
                vec![self.prevented_and_both_draw(*matching)]
            }
            (Replaced::Damage(matching), Rewrite::PreventAndPutCounter(kind)) => {
                vec![self.prevented_matching_for_a_counter(*matching, kind)]
            }
            (Replaced::Damage(matching), Rewrite::AsCounters(kind)) => {
                vec![self.damage_as_counters(*matching, kind)]
            }
            (Replaced::Damage(matching), Rewrite::AsCountersOnThis(kind)) => {
                vec![self.damage_as_counters_on_this(*matching, kind)]
            }
            (Replaced::DamageTo(players), Rewrite::PreventAll) => {
                vec![self.prevented_to(players)]
            }
            (Replaced::DamageTo(players), Rewrite::PreventAndPutCounter(kind)) => {
                let whom = self.player(players);
                vec![prevention::prevented_for_a_counter(&whom, this, kind)]
            }
            (Replaced::DamageToThis, Rewrite::PreventAndPutCounter(kind)) => {
                vec![prevention::prevented_for_a_counter(this, this, kind)]
            }
            (Replaced::NoncombatDamageToThis, Rewrite::PreventAndAddCounters(kind)) => {
                let counter =
                    super::super::words::with_article(&format!("{} counter", kind.name()));
                vec![
                    format!("if noncombat damage would be dealt to {this}, prevent that damage"),
                    format!("put {counter} on {this} for each 1 damage prevented this way"),
                ]
            }
            (Replaced::DamageToThis, Rewrite::PreventAndAddCounters(kind)) => {
                let name = kind.name();
                vec![format!(
                    "if damage would be dealt to {this}, prevent that damage and put that many \
                     {name} counters on it"
                )]
            }
            // The condition stands before it: "if you control a creature, damage that would ...".
            (Replaced::DamageTo(players), Rewrite::DamageLifeFloor(n)) => {
                vec![self.life_floor(players, n)]
            }
            (Replaced::DamageToThis, Rewrite::PreventAndRemoveOneCounter(kind)) => {
                let name = kind.name();
                vec![format!(
                    "if damage would be dealt to {this} while it has a {name} counter on it, \
                     prevent that damage and remove a {name} counter from it"
                )]
            }
            (Replaced::DamageToThis, Rewrite::PreventAlwaysAndRemoveOneCounter(kind)) => {
                let counter = with_article(&format!("{} counter", kind.name()));
                vec![format!(
                    "if {this} would be dealt damage, prevent that damage and remove {counter} \
                     from it"
                )]
            }
            (Replaced::DamageToThis, Rewrite::PreventAndRemoveCounters(kind, then)) => {
                self.prevented_to_remove_counted(kind, then)
            }
            (Replaced::DamageToThis, Rewrite::PreventRemoveAndDistribute { remove, give }) => {
                vec![self.prevented_to_distribute(remove, give)]
            }
            (Replaced::DamageToThis, Rewrite::PreventAndRemoveUpTo(kind)) => {
                vec![self.prevented_to_remove(kind, None)]
            }
            (Replaced::DamageToThis, Rewrite::PreventOnePerCounterRemoved(kind)) => {
                let name = kind.name();
                vec![format!(
                    "for each 1 damage that would be dealt to {this}, if it has a {name} counter \
                     on it, remove a {name} counter from it and prevent that 1 damage"
                )]
            }
            (Replaced::DamageToThis, Rewrite::PreventRemoveAndCreateTokens(kind, token)) => {
                vec![self.prevented_to_remove(kind, Some(token.0))]
            }
            (Replaced::DamageToThis, Rewrite::PreventAndSourceControllerDraws) => {
                prevention::source_controller_draws(this)
            }
            (Replaced::DamageToThis, Rewrite::PreventAndGiveToOpponent) => {
                vec![format!(
                    "if damage would be dealt to {this}, prevent that damage and an opponent of \
                     your choice gains control of it"
                )]
            }
            (Replaced::DamageToThis, Rewrite::PreventAndTrigger(then)) => {
                let mut clauses = vec![format!(
                    "if damage would be dealt to {this}, prevent that damage"
                )];
                clauses.extend(self.when_prevented(then));
                clauses
            }
            (Replaced::Damage(matching), Rewrite::DealtTo(objects)) => {
                vec![self.redirected_damage(*matching, objects)]
            }
            (Replaced::Damage(matching), Rewrite::DealtToItsController) => {
                vec![self.redirected_damage_to(*matching, "its controller")]
            }
            (Replaced::DamageTo(players), Rewrite::DealtTo(objects)) => {
                let whom = self.player(players);
                let instead = self.objects(objects);
                vec![format!(
                    "all damage that would be dealt to {whom} is dealt to {instead} instead"
                )]
            }
            _ => return None,
        })
    }
}
