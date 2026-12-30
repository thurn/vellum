//! A target together with the permanents that share its name.

use super::super::filters::Kind;
use super::Ctx;
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// "Target nonland permanent an opponent controls and all other nonland permanents your
    /// opponents control with the same name as that permanent". The others include the target
    /// itself, which is acted on once either way. `None` for any other pair.
    pub(super) fn and_all_other_namesakes(
        &mut self,
        one: Objects,
        other: Objects,
    ) -> Option<String> {
        let (
            Objects::Target(n),
            Objects::InZoneOf {
                zone: Zone::Battlefield,
                players: Players::EachOpponent,
                filter: Filter::All(&[kind, Filter::SameNameAs(&Objects::Target(of))]),
            },
        ) = (one, other)
        else {
            return None;
        };
        if n != of {
            return None;
        }
        let target = self.objects(one);
        let nouns = (self.noun(kind, Kind::Permanent)).plural(Kind::Permanent);
        let named = self.same_name_as(Objects::Target(of));
        Some(format!(
            "{target} and all other {nouns} your opponents control with the same name as {named}"
        ))
    }
}
