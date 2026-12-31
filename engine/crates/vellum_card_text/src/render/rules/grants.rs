//! Alternative and additional costs, and the keywords and abilities that a rule gives to spells.

use super::super::Ctx;
use crate::continuous::FirstKeyword;
use crate::continuous::Governed;
use crate::continuous::RuleChange;
use crate::{Filter, Players};

impl Ctx {
    /// Alternative and additional costs, and the keywords and abilities that a rule gives to spells.
    pub(super) fn granted_to_spells(&mut self, rule: &RuleChange, who: &str) -> String {
        match rule.what {
            Governed::AlternativeCost { .. } => self.alternative_cost(rule, who),
            Governed::PayManaValueInstead(spells) => self.pay_mana_value_instead(spells, who),
            Governed::KeyedCost {
                spells,
                keyword,
                cost,
            } => self.keyed_cost(spells, who, keyword, cost),
            Governed::GraveyardKeyed {
                cards,
                keyword,
                cost,
            } => self.graveyard_keyed(rule.players, cards, keyword, cost),
            Governed::GrantWarp { cards, cost } => self.hand_has_warp(cards, cost),
            Governed::GrantEvoke { filter, from, cost } => self.granted_evoke(filter, from, cost),
            Governed::GrantOffspring { spells, cost } => self.granted_offspring(spells, cost),
            Governed::GrantStickerKicker { spells, cost } => {
                self.granted_sticker_kicker(spells, cost)
            }
            Governed::GrantBlitzAtManaCost(spells) => self.granted_blitz(spells),
            Governed::CastFreeOnceEachTurn { spells, from } => {
                self.free_once_each_turn(spells, from)
            }
            Governed::LifeForManaValueOnce { spells, from } => {
                self.life_for_mana_value_once(spells, from)
            }
            Governed::CollectEvidenceInstead { spells, evidence } => {
                self.evidence_instead(rule.players, spells, evidence, who)
            }
            Governed::GrantPayment { spells, keyword } => {
                self.granted_payment(spells, rule.players, who, keyword)
            }
            Governed::GrantCastAbility { spells, grant } => {
                self.granted_cast_ability(spells, rule.players, who, grant)
            }
            Governed::GrantFirstCastAbility { spells, grant } => {
                let keyword = self.cast_ability_keyword(grant);
                self.first_spell_has(spells, rule.players, who, keyword)
            }
            Governed::GrantFirstCastKeyword { spells, keyword } => {
                let keyword = match keyword {
                    FirstKeyword::Payment(keyword) => {
                        crate::continuous::payment_keyword(keyword).to_owned()
                    }
                    FirstKeyword::Casualty(minimum) => format!("casualty {minimum}"),
                    FirstKeyword::Assist => "assist".to_owned(),
                };
                self.first_spell_has(spells, rule.players, who, &keyword)
            }
            Governed::GrantEmerge { spells } => self.granted_emerge(spells, who),
            Governed::GrantMadness(cards) => self.granted_madness(cards),
            Governed::GrantRebound(spells) => self.granted_keyword(spells, "rebound"),
            Governed::GrantSplitSecond(Filter::PaidWithManaFrom(from))
                if rule.players == Players::You =>
            {
                let mana = super::super::filters::mana_from(from);
                format!("each spell you cast has split second if {mana} was spent to cast it")
            }
            Governed::GrantSplitSecond(spells) => self.granted_keyword(spells, "split second"),
            Governed::GrantConspire(spells) => self.granted_conspire(spells, None),
            Governed::GrantConspireFrom { spells, from } => {
                self.granted_conspire(spells, Some(from))
            }
            Governed::GrantCasualty { spells, minimum } => self.granted_casualty(spells, minimum),
            Governed::GrantReplicateCost { spells, cost } => self.granted_replicate(spells, cost),
            Governed::PayMoreForCounters { spells, counter } => {
                self.pays_more_for_counters(spells, counter)
            }
            Governed::GrantReplicate(spells) => self.granted_replicate_at_mana_cost(spells),
            _ => unreachable!("a rule of another group"),
        }
    }
}
