//! The words of an effect that gives cards that are no permanents an ability.

use super::Ctx;
use crate::GrantIx;

impl Ctx {
    /// "[Cards] gain [ability] until end of turn. The [keyword] cost is equal to its mana cost"
    /// ([`crate::Effect::GrantCardAbility`]).
    pub(super) fn grant_card_ability(&mut self, grant: crate::effect::CardGrant) -> Vec<String> {
        let plural = self.is_plural(grant.cards);
        let what = self.objects(grant.cards);
        let gains = if plural { "gain" } else { "gains" };
        if let Some(name) = self.keyword_for_its_mana_cost(grant.grant) {
            return vec![
                format!("{what} {gains} {name} until end of turn"),
                format!("the {name} cost is equal to its mana cost"),
            ];
        }
        vec![format!(
            "{what} {gains} {} until end of turn",
            self.granted(grant.grant)
        )]
    }

    /// The ability `ix` that a static ability gives cards, after "has": "unearth {2}", or
    /// "scavenge. The scavenge cost is equal to its mana cost"
    /// ([`crate::Modification::GrantToCards`]).
    pub(super) fn given_to_cards(&mut self, ix: GrantIx) -> String {
        match self.keyword_for_its_mana_cost(ix) {
            Some(name) => format!("{name}. The {name} cost is equal to its mana cost"),
            None => self.granted(ix),
        }
    }

    /// The keyword alone of the granted ability `ix`, if its cost is its card's mana cost, which is
    /// said in a sentence of its own.
    fn keyword_for_its_mana_cost(&mut self, ix: GrantIx) -> Option<String> {
        let ability = (self.face).and_then(|face| face.grants.get(ix.index()))?;
        if !ability.cost().is_its_mana_cost() {
            return None;
        }
        let line = self.granted(ix);
        line.split(' ').next().map(str::to_owned)
    }
}
