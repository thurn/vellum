//! The words of an effect that gives cards that are no permanents an ability.

use super::Ctx;

impl Ctx {
    /// "[Cards] gain [ability] until end of turn. The [keyword] cost is equal to its mana cost"
    /// ([`crate::Effect::GrantCardAbility`]).
    pub(super) fn grant_card_ability(&mut self, grant: crate::effect::CardGrant) -> Vec<String> {
        let plural = self.is_plural(grant.cards);
        let what = self.objects(grant.cards);
        let gains = if plural { "gain" } else { "gains" };
        let ability = self
            .face
            .and_then(|face| face.grants.get(grant.grant.index()));
        if ability.is_some_and(|a| a.cost().is_its_mana_cost()) {
            // The keyword alone: its cost is said in a sentence of its own.
            let line = self.granted(grant.grant);
            let name = line.split(' ').next().unwrap_or_default();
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
}
