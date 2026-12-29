//! Whose the objects of an instruction are, which decides between "your", "their" and "its owner's"
//! hand, library or graveyard.

use super::super::Ctx;
use super::graveyard_arrival;
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// Whether `objects` is one target that must be a card in an opponent's graveyard.
    pub(in crate::render) fn opponents_graveyard_target(&self, objects: Objects) -> bool {
        let Objects::Target(n) = objects else {
            return false;
        };
        let opponents = |filter: &crate::Filter| {
            matches!(
                *filter,
                crate::Filter::Whose(&Players::EachOpponent)
                    | crate::Filter::Owned(&Players::EachOpponent)
            )
        };
        self.targets.get(n.index()).is_some_and(|spec| {
            spec.kind == crate::TargetKind::GraveyardCard
                && !spec.several()
                && match spec.filter {
                    crate::Filter::All(filters) => filters.iter().any(opponents),
                    filter => opponents(&filter),
                }
        })
    }

    /// Whether `objects` is a target that must be a card in its chooser's own graveyard.
    pub(in crate::render) fn own_graveyard_target(&self, objects: Objects) -> bool {
        if let Objects::And(first, then) = objects {
            return self.own_graveyard_target(*first) && self.own_graveyard_target(*then);
        }
        let Objects::Target(spec) = objects else {
            // "That card", which the trigger says was put into your graveyard.
            return objects == Objects::TriggeredOn && self.put_into_your_graveyard_by_opponent();
        };
        self.targets.get(spec.index()).is_some_and(|t| {
            matches!(
                t.kind,
                crate::TargetKind::GraveyardCard | crate::TargetKind::GraveyardOrExiledCard
            ) && only_yours(t.filter)
        })
    }

    /// Whether `objects` is several target cards in an opponent's graveyard, which Oracle text
    /// returns "to their hand".
    pub(in crate::render) fn opponents_graveyard_targets(&self, objects: Objects) -> bool {
        let Objects::Target(spec) = objects else {
            return false;
        };
        self.is_plural(objects)
            && self.targets.get(spec.index()).is_some_and(|target| {
                target.kind == crate::TargetKind::GraveyardCard
                    && target.filter == Filter::Owned(&Players::EachOpponent)
            })
    }

    /// Whether `objects` is what was chosen for "any number of target" permanents.
    pub(in crate::render) fn any_number_of_targets(&self, objects: Objects) -> bool {
        let Objects::Target(spec) = objects else {
            return false;
        };
        (self.targets.get(spec.index()))
            .is_some_and(|spec| spec.count == u8::MAX && !spec.up_to_x && !spec.up_to_carried)
    }

    /// Whether `objects` is permanents you control, which Oracle text returns to "their
    /// owner's hand": "all creatures you control", "two target lands you control".
    pub(in crate::render) fn all_you_control(&self, objects: Objects) -> bool {
        let yours = |filter: Filter| {
            filter == Filter::Whose(&Players::You)
                || matches!(filter, Filter::All(parts) if parts.contains(&Filter::Whose(&Players::You)))
        };
        if let Objects::And(first, then) = objects {
            self.all_you_control(*first) && self.all_you_control(*then)
        } else if let Objects::Target(spec) = objects {
            (self.targets.get(spec.index()))
                .is_some_and(|t| t.kind == crate::TargetKind::Permanent && yours(t.filter))
        } else if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = objects
        {
            yours(filter)
        } else {
            objects == Objects::This
        }
    }

    /// Whether `objects` is the card a "put into your graveyard" trigger saw: a card in a
    /// graveyard is in its owner's (CR 404.1), so its library and hand are "yours".
    pub(in crate::render) fn put_into_your_graveyard(&self, objects: Objects) -> bool {
        objects == Objects::TriggeredOn
            && self.trigger.is_some_and(|trigger| {
                graveyard_arrival(trigger.event) && trigger.whose == Players::You
            })
    }
}

/// Whether every card `filter` accepts is yours: it says so, or each of its alternatives does.
fn only_yours(filter: Filter) -> bool {
    if let Filter::All(parts) = filter {
        parts.iter().any(|&part| only_yours(part))
    } else if let Filter::AnyOf(each) = filter {
        each.iter().all(|&one| only_yours(one))
    } else {
        matches!(
            filter,
            Filter::Whose(Players::You) | Filter::Owned(Players::You)
        )
    }
}
