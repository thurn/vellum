//! What an epic spell's copies are made from: the spell as it resolved, kept while its delayed
//! ability waits (see CR 702.50a).
//!
//! Implements: none. The parent module keeps what is known of departed objects.

use super::{Announced, ColorsAndGift, DepartedSpell};
use crate::copiable::additions::Addition;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::reference::Spell;
use crate::stack::Shares;
use crate::state::{StackEntry, State};
use crate::table::{Capability, GameTable};

impl<L: Layout> State<L> {
    /// Keeps `entry`, the resolving `spell`'s, for the delayed ability that copies it at each
    /// upkeep, with the copiable values each copy gets: the spell's "except for its epic ability"
    /// (see CR 702.50a). The row lasts while that ability waits, whatever other spells leave the
    /// stack, since [`State::departed_spell`] finds each by its own object. It has the choices
    /// made for the spell (see [CR 707.10]): "including modes, targets, the value of X, and
    /// additional or alternative costs."
    ///
    /// # Errors
    ///
    /// [`Full`] if the table of departed spells, or the spell's list of copy exceptions, has no
    /// room.
    ///
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    #[cold]
    #[inline(never)]
    pub fn keep_epic_spell(
        &mut self,
        t: &GameTable,
        spell: Spell<L>,
        entry: &StackEntry<L>,
        damage_shares: Shares<L>,
    ) -> Result<(), Full> {
        let slot = spell.slot();
        let without = Addition::without_epic(entry.card(), entry.face());
        let modes = if t.can(Capability::ModalSpells) {
            self.spell_modes(slot)
        } else {
            vellum_card::ModePicks::default()
        };
        let row = DepartedSpell {
            entry: entry.clone(),
            copiable: self.copiable(slot).with_addition(without)?,
            damage_shares,
            announced: Announced::of(modes, self.chosen(slot)),
            colors_and_gift: ColorsAndGift::of(vellum_card::Colors::NONE, self.gift_to(slot), 0),
            times_kicked: self.times_kicked(slot),
            choices: self.choices_to_keep(t, slot)?,
            ..DepartedSpell::default()
        };
        self.departed_spells.push(row)
    }

    /// Whether `row` is a spell that a waiting epic ability copies ([`State::keep_epic_spell`]).
    pub(super) fn copied_each_upkeep(&self, row: &DepartedSpell<L>) -> bool {
        let spell = row.entry.spell();
        row.copiable.lacks_epic() && self.delayed.iter().any(|d| d.of.source == spell)
    }
}
