//! Groups that are said one member at a time: "each creature ...".

use super::super::Ctx;
use super::super::filters::Kind;
use crate::continuous::Modification;
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// "Each creature you control with flying, deathtouch, and/or lifelink": permanents with
    /// any of three or more keywords, which are said one at a time.
    pub(super) fn each_with_any_keyword(&mut self, objects: Objects) -> Option<String> {
        let Objects::All {
            filter: Filter::All(all),
            ..
        } = objects
        else {
            return None;
        };
        let several = all.iter().any(|part| {
            matches!(part, Filter::AnyOf(any) if any.len() >= 3
                && any.iter().all(|each| matches!(each, Filter::Keywords(_))))
        });
        several.then(|| {
            let one = self.one_of_counted(objects).replace(", or ", ", and/or ");
            format!("each {one}")
        })
    }

    /// "Each creature you control that's a Wolf or a Werewolf": creatures with either of
    /// several subtypes are said one at a time, so that a creature with both is counted once.
    pub(in crate::render) fn each_of_either_subtype(&mut self, objects: Objects) -> Option<String> {
        let Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(all),
        } = objects
        else {
            return None;
        };
        let either = all.contains(&Filter::Types(crate::Types::CREATURE))
            && all.iter().any(|part| {
                matches!(part, Filter::AnyOf(any) if any.len() >= 2
                    && any.iter().all(|each| matches!(each, Filter::SubtypeWord(_))))
            });
        either.then(|| format!("each {}", self.one_of_counted(objects)))
    }

    /// "Each creature target player controls loses all abilities and becomes a blue Frog": a
    /// target player's permanents that each become a subtype are said one at a time.
    pub(super) fn each_targets_becoming(
        &mut self,
        objects: Objects,
        modifications: &[Modification],
    ) -> Option<String> {
        let Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: players @ Players::Target(_),
            filter,
        } = objects
        else {
            return None;
        };
        let becomes = modifications
            .iter()
            .any(|m| matches!(m, Modification::SetSubtypeWord(_)));
        becomes.then(|| {
            let one = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
            format!("each {one} {}", self.controls(*players, true))
        })
    }

    /// "Each noncreature artifact you control becomes a 4/4 artifact creature": noncreature
    /// artifacts being animated with a fixed base power and toughness are said one at a time.
    pub(super) fn each_noncreature_artifact_becoming(
        &mut self,
        objects: Objects,
        modifications: &[Modification],
    ) -> Option<String> {
        let Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(parts),
        } = objects
        else {
            return None;
        };
        let noncreature = parts.contains(&Filter::Types(crate::Types::ARTIFACT))
            && parts.contains(&Filter::Not(&Filter::Types(crate::Types::CREATURE)));
        let animated = super::super::combined::artifact_creature_base(modifications).is_some();
        (noncreature && animated).then(|| format!("each {}", self.one_of_counted(objects)))
    }
}

/// "Loses all abilities and becomes a blue Frog with base power and toughness 1/1": the new
/// creature type and size are said as one thing.
pub(super) fn becomes_a_frog(modifications: &[Modification]) -> bool {
    let any = |part: fn(&Modification) -> bool| modifications.iter().any(part);
    any(|m| matches!(m, Modification::LoseAllAbilities))
        && any(|m| matches!(m, Modification::SetSubtypeWord(_)))
        && any(|m| matches!(m, Modification::SetBasePt(..)))
}
