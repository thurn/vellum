//! Wording for a devotion (CR 700.5), and for a static ability whose condition compares one.

use crate::{Amount, Comparison, Condition, LayerSpec, Modification, Objects, Players, Types};

use super::Ctx;
use super::words::{colors_in_pair_order, list, number};

impl Ctx {
    /// "Your devotion to black", "your devotion to white and black" (CR 700.5).
    pub(super) fn devotion(&mut self, players: Players, colors: crate::Colors) -> String {
        let colors = list(&colors_in_pair_order(colors), "and");
        format!("{} devotion to {colors}", self.possessive(players))
    }

    /// A Theros God's "As long as your devotion to red is less than five, Purphoros isn't a
    /// creature." ([`crate::not_creature_below_devotion`]), or `None` for another static
    /// ability.
    pub(super) fn below_devotion(&mut self, layer: &LayerSpec) -> Option<String> {
        let LayerSpec {
            affected: Objects::This,
            condition:
                Some(Condition::Compare(
                    Amount::Devotion { players, colors },
                    Comparison::LessThan,
                    Amount::Fixed(n),
                )),
            modifications: &[Modification::RemoveTypes(types)],
        } = *layer
        else {
            return None;
        };
        if types != Types::CREATURE {
            return None;
        }
        let devotion = self.devotion(players, colors);
        Some(format!(
            "as long as {devotion} is less than {}, {} isn't a creature",
            number(n),
            self.this
        ))
    }
}
