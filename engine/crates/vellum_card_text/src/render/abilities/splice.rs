//! Splice's keyword line (CR 702.47a).

use super::{Ctx, Filter, mana_text};
use crate::render::card::dashed_cost;
use crate::render::filters::Kind;

impl Ctx {
    /// Splice's keyword line ([CR 702.47a]), "Splice onto Arcane {1}{R}", with Oracle's
    /// reminder text. The quality is said as the spell's adjectives, as Oracle says "Arcane".
    ///
    /// [CR 702.47a]: https://yawgatog.com/resources/magic-rules/#R70247a
    pub(super) fn splice(&mut self, quality: &Filter, cost: crate::Cost, reminder: bool) -> String {
        // The keyword names the quality alone ("Splice onto Arcane"), and its reminder the
        // spell that has it ("an Arcane spell").
        let spell = self.noun(*quality, Kind::Spell).singular(Kind::Spell);
        let named = spell.strip_suffix(" spell").unwrap_or(&spell);
        // A cost with parts other than mana is written after a dash: "Splice onto
        // Arcane—Sacrifice two Mountains."
        let line = if cost.parts().is_empty() {
            format!("Splice onto {named} {}", mana_text(cost.mana))
        } else {
            let cost = dashed_cost(self, cost.mana, cost.parts());
            format!("Splice onto {named}\u{2014}{cost}.")
        };
        if !reminder {
            return line;
        }
        let article = crate::render::words::article(&spell);
        format!(
            "{line} (As you cast {article} {spell}, you may reveal this card \
             from your hand and pay its splice cost. If you do, add this card's effects to that \
             spell.)"
        )
    }
}
