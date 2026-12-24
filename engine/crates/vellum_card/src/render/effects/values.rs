//! What a player chooses that is no object ([`Effect::ChooseValue`]), and tapping.
//!
//! [`Effect::ChooseValue`]: crate::Effect::ChooseValue

use super::Ctx;
use crate::ChosenKind;
use crate::effect::{Objects, Players};
use crate::filter::Filter;

impl Ctx {
    /// "Choose a color", or a value among those a filter accepts.
    pub(super) fn choose_value(
        &mut self,
        player: Players,
        kind: ChosenKind,
        among: Option<&Filter>,
    ) -> String {
        let what = match (kind, among) {
            (_, None) => crate::render::chosen::kind(kind).to_owned(),
            // "Choose artifact or enchantment".
            (ChosenKind::CardType, Some(&Filter::Types(types))) => {
                crate::render::words::types(types).join(" or ")
            }
            (ChosenKind::CardType, Some(&Filter::Not(&Filter::Types(types)))) => {
                let left_out = crate::render::words::types(types).join(" or ");
                format!("a card type other than {left_out}")
            }
            // "Choose a nonland card name", as Cabal Therapy says.
            (_, Some(among)) => {
                let kind = crate::render::filters::Kind::Card(None);
                format!("{} name", self.noun(*among, kind).indefinite(kind))
            }
        };
        self.clause(player, ("choose", "chooses"), |_| what)
    }

    pub(super) fn tap(&mut self, objects: Objects) -> String {
        // "For each opponent, tap up to one target ..." leads its sentence.
        let each = matches!(objects, Objects::Target(spec)
            if self.targets.get(spec.index()).is_some_and(|t| t.per_opponent));
        let lead = if each { "for each opponent, " } else { "" };
        format!("{lead}tap {}", self.objects(objects))
    }
}
