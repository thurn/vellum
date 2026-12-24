//! The words for a cost that only chooses an object, as Close Encounter's and Monstrous
//! Emergence's additional costs do.

use super::Ctx;
use super::filters::Kind;
use crate::ids::Zone;
use crate::{AbilityKind, Filter, Objects, Players, Words};

impl Ctx {
    /// The objects a cost chooses among: "a creature you control or a warped creature card you
    /// own in exile", or "a creature you control or reveal a creature card from your hand", since a
    /// card is chosen in a hand by revealing it. `None` for objects that a cost can't choose among.
    pub(super) fn choosable(&mut self, objects: Objects) -> Option<String> {
        if let Objects::And(one, other) = objects {
            return Some(format!(
                "{} or {}",
                self.choosable(*one)?,
                self.choosable(*other)?
            ));
        }
        let Objects::All { zone, filter } = objects else {
            return None;
        };
        let kind = if zone == Zone::Battlefield {
            Kind::Permanent
        } else {
            Kind::Card(None)
        };
        // The filter of cards in a hand asks for the payer's own, which "your hand" says.
        let filter = if let Filter::All([kinds, Filter::Whose(Players::You)]) = &filter
            && zone == Zone::Hand
        {
            *kinds
        } else {
            filter
        };
        let noun = self.noun(filter, kind).indefinite(kind);
        Some(if zone == Zone::Exile {
            format!("{noun} in exile")
        } else if zone == Zone::Hand {
            format!("reveal {noun} from your hand")
        } else {
            noun
        })
    }
}

/// What an additional cost has its payer choose among ([`CostPart::Choose`]): "a creature you
/// control or a warped creature card you own in exile".
pub fn render_choosable(objects: Objects, words: &Words) -> Option<String> {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(AbilityKind::Spell)
    };
    ctx.choosable(objects)
}
