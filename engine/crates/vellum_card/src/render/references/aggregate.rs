//! "The greatest power among [objects]" and "the number of [quality] among [objects]".

use super::super::Ctx;
use super::super::conditions::kind_of;
use super::super::filters::Kind;
use crate::effect::{Objects, Players, Quality};
use crate::filter::{Filter, Stat};

impl Ctx {
    /// "The greatest power among creatures you control" ([`crate::Amount::Greatest`]).
    pub(super) fn greatest(&mut self, stat: Stat, objects: Objects) -> String {
        let stat = stat.name();
        format!(
            "the greatest {stat} among {}",
            self.counted_objects(objects)
        )
    }

    /// "The greatest number of creatures you control that have a creature type in common"
    /// ([`crate::Amount::GreatestSharingCreatureType`]).
    pub(super) fn greatest_sharing_creature_type(&mut self, objects: Objects) -> String {
        format!(
            "the greatest number of {} that have a creature type in common",
            self.counted_objects(objects)
        )
    }

    /// "[It] is dealt excess damage this way", after which "that much" is that damage.
    pub(in crate::render) fn dealt_excess_damage(&mut self, objects: Objects) -> String {
        self.excess_named = true;
        format!(
            "{} is dealt excess damage this way",
            self.dealt_excess(objects)
        )
    }

    /// What was dealt excess damage ([`crate::Amount::ExcessDamage`]). Of two creatures that
    /// fought, "the creature the opponent controls" tells which.
    fn dealt_excess(&mut self, objects: Objects) -> String {
        if let Objects::Target(n) = objects
            && self.targets.len() > 1
            && let Some(filter) = self.targets.get(n.index()).map(|spec| spec.filter)
            && filter.conjunction().is_some_and(|parts| {
                (parts.iter()).any(|part| matches!(part, Filter::Whose(Players::EachOpponent)))
            })
        {
            let kind = self
                .noun(kind_of(filter), Kind::Permanent)
                .singular(Kind::Permanent);
            return format!("the {kind} the opponent controls");
        }
        self.objects(objects)
    }

    /// "The number of basic land types among lands you control" ([`crate::Amount::Distinct`]).
    pub(super) fn distinct(&mut self, quality: Quality, objects: Objects) -> String {
        // "The number of differently named lands you control": names are counted as an
        // adjective of the objects, not as a quality among them.
        if quality == Quality::Name {
            let objects = self.counted_objects(objects);
            return format!("the number of differently named {objects}");
        }
        let quality = match quality {
            Quality::CardType => "card types",
            Quality::BasicLandType => "basic land types",
            Quality::CreatureType => "creature types",
            Quality::Color => "colors",
            Quality::Power => "different powers",
            Quality::Name => "different names",
            Quality::CounterKind => "different kinds of counters",
            Quality::Controller => "different controllers",
            Quality::ManaValue => "mana values",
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
        Quality::Controller => Some("controllers"),
        Quality::CardType
        | Quality::BasicLandType
        | Quality::CreatureType
        | Quality::Color
        | Quality::CounterKind
        | Quality::ManaValue => None,
    }
}

impl Stat {
    /// The number's name: "power", "mana value".
    pub(in crate::render) const fn name(self) -> &'static str {
        match self {
            Stat::Power => "power",
            Stat::Toughness => "toughness",
            Stat::ManaValue => "mana value",
        }
    }
}

impl Quality {
    /// One value of it: "creature type".
    pub(in crate::render) const fn singular(self) -> &'static str {
        match self {
            Quality::CardType => "card type",
            Quality::BasicLandType => "basic land type",
            Quality::CreatureType => "creature type",
            Quality::Color => "color",
            Quality::Power => "power",
            Quality::Name => "name",
            Quality::CounterKind => "kind of counter",
            Quality::Controller => "controller",
            Quality::ManaValue => "mana value",
        }
    }
}
