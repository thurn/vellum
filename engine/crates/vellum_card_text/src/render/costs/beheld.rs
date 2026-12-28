//! What a cost beholds: "a Dragon", "three Elementals", "two creatures" ([`Beheld`]).

use crate::cost::Beheld;
use crate::render::Ctx;
use crate::render::filters::Kind;
use crate::render::words::number;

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
        let objects = self.beheld_objects(beheld);
        if beheld.choose_type {
            format!("choose a creature type and behold {objects} of that type")
        } else {
            format!("behold {objects}")
        }
    }
}
