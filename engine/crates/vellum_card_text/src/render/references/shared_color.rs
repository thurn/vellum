//! "Target creature and each other creature that shares a color with it": radiance's group.

use super::Ctx;
use crate::effect::Objects;
use crate::filter::Filter;
use crate::ids::Zone;

use super::super::filters::Kind;

impl Ctx {
    /// The words for a target and the permanents of a kind that share a color with it, which
    /// include the target itself, so the rest are "each other" one. `None` for any other pair.
    pub(super) fn and_each_other_sharing_a_color(
        &mut self,
        one: Objects,
        other: Objects,
    ) -> Option<String> {
        let (
            Objects::Target(n),
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[kind, Filter::SharesColorWithObjects(&Objects::Target(of))]),
            },
        ) = (one, other)
        else {
            return None;
        };
        if n != of {
            return None;
        }
        let target = self.objects(one);
        let noun = (self.noun(kind, Kind::Permanent)).singular(Kind::Permanent);
        Some(format!(
            "{target} and each other {noun} that shares a color with it"
        ))
    }
}
