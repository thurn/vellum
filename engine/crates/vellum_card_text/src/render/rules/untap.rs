//! The text of an untap that is skipped.

use super::opposing::opposing;
use crate::effect::Objects;
use crate::render::Ctx;
use crate::render::filters::Kind;

impl Ctx {
    /// Renders [`Effect::SwapTapped`](crate::Effect::SwapTapped): "simultaneously untap all tapped
    /// creatures and tap all untapped creatures".
    pub(in crate::render) fn swap_tapped(&mut self, objects: Objects) -> String {
        let what = if let Objects::All { filter, .. } = objects {
            let kind = Kind::Permanent;
            self.noun(filter, kind).plural(kind)
        } else {
            self.objects(objects)
        };
        format!("simultaneously untap all tapped {what} and tap all untapped {what}")
    }

    /// Renders a skipped untap ([`Effect::SkipNextUntap`](crate::Effect::SkipNextUntap)):
    /// "target creature doesn't untap during its controller's next untap step", or, of
    /// targets named before, "it doesn't untap" or "those creatures don't untap during their
    /// controller's next untap step".
    pub(in crate::render) fn skip_next_untap(&mut self, objects: Objects) -> String {
        let plural = self.is_plural(objects);
        let (verb, their) = if plural {
            ("don't", "their")
        } else {
            ("doesn't", "its")
        };
        let subject = if let Objects::Target(n) = objects
            && self.mentioned.get(n.index()) == Some(&true)
        {
            let filter = self.targets[n.index()].filter;
            let that = self.noun(filter, Kind::Permanent).that_permanent();
            if plural {
                format!("those {}s", that.trim_start_matches("that "))
            } else {
                // "Tap target permanent. It doesn't untap during its controller's next untap
                // step": Oracle also says "That creature" for some cards, which a card
                // that prints it pins as a wording difference.
                if opposing(filter) {
                    "that creature".to_owned()
                } else {
                    "it".to_owned()
                }
            }
        } else {
            self.objects(objects)
        };
        // A permanent's own cost or ability is its controller's to use, so of itself it says
        // "your".
        let whose = if objects == Objects::This && self.trigger.is_none() {
            "your".to_owned()
        } else {
            format!("{their} controller's")
        };
        if plural && (self.wording).is_some_and(|wording| wording.names_each_controller()) {
            return format!("{subject} {verb} untap during their controllers' next untap steps");
        }
        format!("{subject} {verb} untap during {whose} next untap step")
    }
}
