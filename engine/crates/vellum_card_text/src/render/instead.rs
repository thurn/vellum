//! Rendering of [`Effect::ExiledInstead`](crate::Effect::ExiledInstead): "If that creature would
//! die this turn, exile it instead." and "If it would leave the battlefield, exile it instead of
//! putting it anywhere else."

use super::Ctx;
use super::filters::Kind;
use crate::effect::{Departure, Objects};

impl Ctx {
    /// "if [objects] would die this turn, exile [it] instead", or "if [objects] would leave the
    /// battlefield, exile [it] instead of putting [it] anywhere else". A target the text has
    /// already named is "that creature" again, as Lava Coil and Elspeth's Smite say it.
    pub(super) fn exiled_instead(&mut self, objects: Objects, of: Departure) -> String {
        if self.dealt_damage_this_way
            && let Objects::Matching(&Objects::Those, filter) = objects
            && matches!(of, Departure::Dying)
        {
            let noun = self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent);
            return format!(
                "if {noun} dealt damage this way would die this turn, exile it instead"
            );
        }
        let plural = self.is_plural(objects);
        let it = if plural { "them" } else { "it" };
        let subject = if let Objects::Target(n) = objects
            && self.fought == Some(n)
        {
            let filter = self.targets[n.index()].filter;
            let noun = self.noun(filter, Kind::Permanent);
            format!("the {}", noun.singular(Kind::Permanent))
        } else if let Objects::Target(n) = objects
            && self.mentioned.get(n.index()) == Some(&true)
        {
            let filter = self.targets[n.index()].filter;
            let that = self.noun(filter, Kind::Permanent).that_one_of();
            if plural {
                format!("those {}s", that.trim_start_matches("that "))
            } else {
                that
            }
        } else {
            self.objects(objects)
        };
        match of {
            Departure::Dying => format!("if {subject} would die this turn, exile {it} instead"),
            Departure::DyingIndefinitely => {
                let verb = if plural { "gain" } else { "gains" };
                format!("{subject} {verb} \"If this creature would die, exile it instead.\"")
            }
            Departure::Leaving => format!(
                "if {subject} would leave the battlefield, exile {it} instead of putting {it} \
                 anywhere else"
            ),
        }
    }
}
