//! The words for a cost that only chooses an object, as Close Encounter's additional cost does.

use super::Ctx;
use super::filters::Kind;
use crate::ids::Zone;
use crate::{AbilityKind, Objects, Words};

impl Ctx {
    /// The objects a cost chooses among: "a creature you control or a warped creature card you
    /// own in exile". `None` for objects that a cost can't choose among.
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
        let noun = self.noun(filter, kind).indefinite(kind);
        Some(if zone == Zone::Exile {
            format!("{noun} in exile")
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
