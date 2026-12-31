//! The words of a choice whose damage is read from a spell.

use super::Ctx;
use super::Kind;
use crate::filter::Filter;

impl Ctx {
    /// "Choose a player who cast one or more ... this turn", and the half of one such spell's
    /// damage dealt to that player.
    pub(super) fn half_of_damage(&mut self, spells: &Filter) -> String {
        let spells = self.noun(*spells, Kind::Spell).plural(Kind::Spell);
        let this = self.this_word();
        format!(
            "choose a player who cast one or more {spells} this turn. {this} deals damage to \
             that player equal to half the damage dealt by one of those {spells} this turn, \
             rounded down"
        )
    }
}
