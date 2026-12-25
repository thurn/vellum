//! The wording of a change to what activating some abilities costs ([`AbilityCost`]): "enchanted
//! artifact's activated abilities cost {2} less to activate", "activated abilities of sources
//! with the chosen name cost {2} more to activate".

use super::Ctx;
use super::filters::Kind;
use super::words::{mana_text, number};
use crate::{AbilityCost, AbilitySources, Amount, CostedAbilities, Objects};

impl Ctx {
    /// A change to what other sources' activated abilities cost: "Enchanted artifact's
    /// activated abilities cost {2} less to activate. This effect can't reduce the mana in that
    /// cost to less than one mana." With `by`, they cost that amount less: "{X} less to activate,
    /// where X is Agatha's power". `who` names the players who activate them.
    pub(super) fn ability_cost_change(
        &mut self,
        cost: AbilityCost,
        by: Option<Amount>,
        who: &str,
    ) -> String {
        use std::fmt::Write as _;
        if cost.only == CostedAbilities::Plot {
            let whose = if who == "you" {
                "your hand"
            } else {
                "their hands"
            };
            let (n, way) = if cost.more > 0 {
                (cost.more, "more")
            } else {
                (cost.less, "less")
            };
            let change = mana_text(crate::ManaCost::generic(n));
            return format!("plotting cards from {whose} costs {change} {way}");
        }
        let mut abilities = self.activated_abilities_of(cost.sources, who);
        let kind = match cost.only {
            CostedAbilities::Any | CostedAbilities::Plot => None,
            CostedAbilities::Equip => Some("equip abilities"),
            CostedAbilities::Exhaust => Some("exhaust abilities"),
        };
        if let Some(kind) = kind {
            abilities = abilities
                .replace("activated abilities", "abilities")
                .replace("abilities", kind);
        }
        if let Some(filter) = cost.targeting {
            let target = if crate::continuous::names_maker(filter) {
                self.objects(Objects::This)
            } else {
                self.noun(*filter, Kind::Permanent)
                    .indefinite(Kind::Permanent)
            };
            let _ = write!(abilities, " that target {target}");
        }
        // An equip ability is no mana ability, so nothing is said of those.
        if !cost.mana_abilities && cost.only != CostedAbilities::Equip {
            abilities.push_str(" that aren't mana abilities");
        }
        let mut text = if let Some(amount) = by {
            format!("{abilities} cost {}", self.less_by(amount, "activate"))
        } else {
            let (change, way) = if cost.more > 0 {
                (cost.more, "more")
            } else {
                (cost.less, "less")
            };
            let change = mana_text(crate::ManaCost::generic(change));
            format!("{abilities} cost {change} {way} to activate")
        };
        if cost.min_mana > 0 {
            let mana = number(cost.min_mana);
            let _ = write!(
                text,
                ". This effect can't reduce the mana in that cost to less than {mana} mana"
            );
        }
        text
    }

    /// The activated abilities of the sources a rule change names: "enchanted artifact's
    /// activated abilities", "activated abilities of creatures you control", "abilities you
    /// activate". `who` names the players who activate them.
    pub(super) fn activated_abilities_of(&mut self, sources: AbilitySources, who: &str) -> String {
        match sources {
            AbilitySources::AttachedTo => {
                let permanent = self.objects(Objects::AttachedTo);
                format!("{permanent}'s activated abilities")
            }
            AbilitySources::Matching(filter) if crate::continuous::names_maker(&filter) => {
                let permanent = self.objects(Objects::This);
                format!("{permanent}'s activated abilities")
            }
            AbilitySources::Matching(filter) => {
                let permanents = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                format!("activated abilities of {permanents}")
            }
            AbilitySources::Others(filter) => {
                let permanents = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                format!("activated abilities of other {permanents}")
            }
            AbilitySources::Any => format!("abilities {who} activate"),
            AbilitySources::Named(_) => {
                "activated abilities of sources with the chosen name".to_owned()
            }
        }
    }
}
