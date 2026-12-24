//! The cards exiled with a permanent, and mana of each color among them
//! ([`crate::Term::EACH_EXILED_COLOR`]).

use crate::effect::Players;
use crate::render::Ctx;

impl Ctx {
    /// "The cards exiled with this artifact", or of a permanent that a craft ability of the card
    /// makes, "the exiled cards used to craft it" (see CR 702.167c), which names the permanent as
    /// `crafted` does.
    pub(in crate::render) fn exiled_with_this(&self, crafted: &str) -> String {
        if self.crafted {
            format!("the exiled cards used to craft {crafted}")
        } else {
            format!("the cards exiled with {}", self.this)
        }
    }

    /// "For each color among the exiled cards used to craft this creature, add one mana of that
    /// color."
    pub(super) fn each_exiled_color(&mut self, player: Players) -> String {
        let cards = self.exiled_with_this(&self.this);
        let add = self.clause(player, ("add", "adds"), |_| {
            "one mana of that color".to_owned()
        });
        format!("for each color among {cards}, {add}")
    }
}
