//! A card returned to the battlefield transformed and attached to something.

use super::Ctx;

impl Ctx {
    /// "Return this card to the battlefield transformed under your control attached to target
    /// opponent" ([`crate::Effect::ReturnTransformedAttached`]).
    pub(in crate::render) fn return_transformed_attached(
        &mut self,
        how: crate::TransformedAttached,
    ) -> Vec<String> {
        let mut said = self.returned(how.cards, " transformed", Some(how.under));
        let host = self.recipients(how.to);
        if let Some(last) = said.last_mut() {
            last.push_str(" attached to ");
            last.push_str(&host);
        }
        said
    }
}
