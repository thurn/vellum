//! "As long as this creature is untapped, noncreature artifacts you control can't be enchanted, they
//! have indestructible, and other players can't gain control of them.": three static abilities about
//! the same permanents under one condition, said in one sentence. And the opposite, a permanent with
//! shroud that one player may target.

use super::Ctx;
use super::filters::Kind;
use crate::{Duration, Filter, Governed, Objects, RuleChange};

impl Ctx {
    /// The paragraph that says a ban on enchanting some permanents, what they have and a ban on
    /// gaining control of them, and that it says the first three of `abilities`.
    pub(super) fn kept_from_others(
        &mut self,
        abilities: &[crate::Ability],
    ) -> Option<(String, usize)> {
        let [enchanting, layered, control, ..] = abilities else {
            return None;
        };
        let Governed::BecomeEnchanted(objects @ Objects::All { filter, .. }) =
            enchanting.rule()?.what
        else {
            return None;
        };
        let (layer, given) = (layered.layer()?, control.rule()?);
        let condition = layer.condition?;
        if !matches!(given.what, Governed::GainControl(these) if these == objects)
            || layer.affected != objects
            || enchanting.condition() != Some(&condition)
            || control.condition() != Some(&condition)
        {
            return None;
        }
        self.begin(&[], None);
        let condition = self.condition(condition);
        let banned = self.rule_change(enchanting.rule()?);
        let who = banned.strip_suffix(" can't be enchanted")?;
        let has = self.layered(layer);
        let has = has.strip_prefix(who)?;
        let others = self.rule_change(given);
        let others = others.strip_suffix(who)?;
        // "Those artifacts": the noun alone.
        let types = match filter {
            Filter::All(parts) => {
                (parts.iter().copied()).find(|f| matches!(f, Filter::Types(_)))?
            }
            only => only,
        };
        let those = self.noun(types, Kind::Permanent).plural(Kind::Permanent);
        Some((
            super::abilities::sentences(&[
                format!("as long as {condition}, {banned}, they{has}, and {others}them"),
                format!("this effect doesn't remove Auras already attached to those {those}"),
            ]),
            3,
        ))
    }
    /// "Until end of turn, [this] can be the target of spells and abilities controlled by target player
    /// as though it didn't have shroud."
    pub(super) fn open_to_a_player(
        &mut self,
        rule: &RuleChange,
        duration: Duration,
    ) -> Option<String> {
        let (Governed::IgnoreShroud(objects), Duration::EndOfTurn) = (rule.what, duration) else {
            return None;
        };
        let (this, who) = (self.objects(objects), self.player(rule.players));
        Some(format!(
            "until end of turn, {this} can be the target of spells and abilities controlled by {who} \
             as though it didn't have shroud"
        ))
    }
}
