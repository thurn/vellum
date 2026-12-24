//! What an effect that lets a card be cast from a graveyard for a keyword says: "gains flashback
//! until end of turn. The flashback cost is equal to its mana cost", and "gains flashback {0} until
//! end of turn instead".

use super::Ctx;
use super::lent;
use crate::continuous::FlashbackCost;
use crate::effect::{Condition, Effect, GraveyardKeyword, Objects};

impl Ctx {
    /// "Target instant card in your graveyard gains flashback until end of turn. The
    /// flashback cost is equal to its mana cost." and the same of harmonize: "Its harmonize cost
    /// is equal to its mana cost." Flashback for a cost of its own is one sentence.
    pub(super) fn gain_graveyard_cast(
        &mut self,
        cards: Objects,
        keyword: GraveyardKeyword,
    ) -> Vec<String> {
        let plural = self.is_plural(cards);
        let what = self.objects(cards);
        let gains = if plural { "gain" } else { "gains" };
        let name = keyword.name();
        let whose = match keyword {
            GraveyardKeyword::Flashback(cost @ FlashbackCost::Generic(_)) => {
                let flashback = lent::flashback(cost);
                return vec![format!("{what} {gains} {flashback} until end of turn")];
            }
            GraveyardKeyword::Flashback(FlashbackCost::ItsManaCost) => "the",
            GraveyardKeyword::Harmonize => "its",
        };
        vec![
            format!("{what} {gains} {name} until end of turn"),
            format!("{whose} {name} cost is equal to its mana cost"),
        ]
    }

    /// "[Card] gains flashback until end of turn. The flashback cost is equal to its mana cost.
    /// That card gains flashback {0} until end of turn instead if [condition]": the same card
    /// given flashback for its mana cost, or for a cost of its own under a condition.
    pub(super) fn flashback_instead_if(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            &Effect::GainGraveyardCast {
                objects,
                keyword: GraveyardKeyword::Flashback(cost @ FlashbackCost::Generic(_)),
            },
            Some(
                instruction @ &Effect::GainGraveyardCast {
                    objects: same,
                    keyword: GraveyardKeyword::Flashback(FlashbackCost::ItsManaCost),
                },
            ),
        ) = (then, otherwise)
        else {
            return None;
        };
        if objects != same || self.is_plural(objects) {
            return None;
        }
        let mut clauses = self.effect(instruction);
        let condition = self.condition(condition);
        clauses.push(format!(
            "that card gains {} until end of turn instead if {condition}",
            lent::flashback(cost)
        ));
        Some(clauses)
    }
}
