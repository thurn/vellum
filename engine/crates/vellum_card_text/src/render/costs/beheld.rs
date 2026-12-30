//! What a cost beholds: "a Dragon", "three Elementals", "two creatures" ([`Beheld`]).

use crate::ability::AbilityKind;
use crate::cost::Beheld;
use crate::filter::Filter;
use crate::render::Ctx;
use crate::render::filters::Kind;
use crate::render::words::number;
use crate::words::Words;

impl Ctx {
    /// The objects beheld, cards and permanents alike.
    pub(in crate::render) fn beheld_objects(&mut self, beheld: Beheld) -> String {
        if beheld.count == 1 {
            return self.beheld(*beheld.quality);
        }
        let objects = self
            .noun(*beheld.quality, Kind::Permanent)
            .plural(Kind::Permanent);
        format!("{} {objects}", number(beheld.count))
    }

    /// "Behold three Elementals", or "choose a creature type and behold two creatures of that
    /// type".
    pub(super) fn beholds_many(&mut self, beheld: Beheld) -> String {
        if beheld.count == 0 {
            return "choose a creature type".to_owned();
        }
        let objects = self.beheld_objects(beheld);
        if beheld.choose_type {
            format!("choose a creature type and behold {objects} of that type")
        } else {
            format!("behold {objects}")
        }
    }
}

/// What a cost beholds ([`crate::CostPart::Behold`]) or champion exiles, read through text changes: "a
/// Dragon".
pub fn render_beheld(quality: Filter, words: &Words) -> String {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(AbilityKind::Spell)
    };
    ctx.beheld(quality)
}

/// What a cost beholds, one object or several: "a Dragon", "three Elementals".
pub fn render_beheld_objects(beheld: Beheld, words: &Words) -> String {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(AbilityKind::Spell)
    };
    ctx.beheld_objects(beheld)
}
