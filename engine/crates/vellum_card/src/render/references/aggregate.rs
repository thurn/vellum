//! "The greatest power among [objects]" and "the number of [quality] among [objects]".

use super::super::Ctx;
use crate::effect::{Objects, Quality};
use crate::filter::Stat;

impl Ctx {
    /// "The greatest power among creatures you control" ([`crate::Amount::Greatest`]).
    pub(super) fn greatest(&mut self, stat: Stat, objects: Objects) -> String {
        let stat = match stat {
            Stat::Power => "power",
            Stat::Toughness => "toughness",
            Stat::ManaValue => "mana value",
        };
        format!(
            "the greatest {stat} among {}",
            self.counted_objects(objects)
        )
    }

    /// "The number of basic land types among lands you control" ([`crate::Amount::Distinct`]).
    pub(super) fn distinct(&mut self, quality: Quality, objects: Objects) -> String {
        let quality = match quality {
            Quality::CardType => "card types",
            Quality::BasicLandType => "basic land types",
            Quality::Color => "colors",
            Quality::Power => "different powers",
            Quality::Name => "different names",
        };
        format!(
            "the number of {quality} among {}",
            self.counted_objects(objects)
        )
    }
}

/// What "[objects] with different [quality]" says inside a count, as coven's "three or more
/// creatures with different powers" and Field of the Dead's "seven or more lands with
/// different names". `None` for a quality no card counts that way.
pub(in crate::render) const fn with_different(quality: Quality) -> Option<&'static str> {
    match quality {
        Quality::Power => Some("powers"),
        Quality::Name => Some("names"),
        Quality::CardType | Quality::BasicLandType | Quality::Color => None,
    }
}
