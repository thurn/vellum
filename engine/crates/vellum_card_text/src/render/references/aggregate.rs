//! "The greatest power among [objects]" and "the number of [quality] among [objects]".

use super::super::Ctx;
use super::super::conditions::kind_of;
use super::super::filters::Kind;
use super::super::words::{keywords as keyword_names, list};
use crate::characteristics::{Keywords, Subtype};
use crate::effect::{Amount, Objects, Players, Quality};
use crate::filter::{Filter, Stat};
use crate::ids::Zone;

impl Ctx {
    /// "The greatest power among creatures you control" ([`crate::Amount::Greatest`]).
    pub(super) fn greatest(&mut self, stat: Stat, objects: Objects) -> String {
        let stat = stat.name();
        if objects == crate::COMMANDERS_IN_PLAY_OR_COMMAND_ZONE {
            return format!(
                "the greatest {stat} of a commander you own on the battlefield or in the command zone"
            );
        }
        if objects == Objects::Sacrificed {
            // "Creature", of "a creature with the greatest power among ...".
            let named = self.sacrificed.as_deref().unwrap_or("creature");
            let what = named.split(" with ").next().unwrap_or(named).to_owned();
            return format!("the greatest {stat} among {what}s sacrificed this way");
        }
        format!(
            "the greatest {stat} among {}",
            self.counted_objects(objects)
        )
    }

    /// "The least power among creatures on the battlefield" ([`crate::Amount::Least`]).
    pub(super) fn least(&mut self, stat: Stat, objects: Objects) -> String {
        let stat = stat.name();
        format!("the least {stat} among {}", self.counted_objects(objects))
    }

    /// "The difference between its power and toughness", or between any two amounts
    /// ([`crate::Amount::AbsoluteDifference`]).
    pub(super) fn difference_between(&mut self, a: Amount, b: Amount) -> String {
        if let (Amount::Power(of), Amount::Toughness(same)) = (a, b)
            && of == same
        {
            return format!("the difference between {} and toughness", self.amount(a));
        }
        if let (Amount::Greatest(stat, Objects::Those), Amount::Least(same, Objects::Those)) =
            (a, b)
            && stat == same
        {
            return format!(
                "the difference between the chosen creatures' {}s",
                stat.name()
            );
        }
        let (a, b) = (self.amount(a), self.amount(b));
        format!("the difference between {a} and {b}")
    }

    /// "It has the least power or is tied for least power among creatures on the battlefield": its
    /// power is at most the least among them.
    pub(in crate::render) fn has_the_least(
        &mut self,
        who: Objects,
        stat: Stat,
        among: Objects,
    ) -> String {
        let (who, stat) = (self.objects(who), stat.name());
        let among = self.counted_objects(among);
        format!("{who} has the least {stat} or is tied for least {stat} among {among}")
    }

    /// "The number of Goblins it devoured" ([`crate::Amount::DevouredMatching`]).
    pub(super) fn devoured_matching(&mut self, objects: Objects, filter: Filter) -> String {
        let those = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        format!("the number of {those} {} devoured", self.objects(objects))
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
        if objects == Objects::TriggeredOn && self.trigger.is_some() {
            return format!(
                "{} was dealt excess damage this turn",
                self.objects(objects)
            );
        }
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

    /// "The number of abilities from among flying, first strike, and haste found among creatures
    /// you control" ([`crate::Amount::AbilitiesAmong`]).
    pub(super) fn abilities_among(&mut self, listed: Keywords, objects: Objects) -> String {
        let listed = list(&listed_abilities(listed), "and");
        let objects = self.counted_objects(objects);
        format!("the number of abilities from among {listed} found among {objects}")
    }

    /// "The number of basic land types among lands you control" ([`crate::Amount::Distinct`]).
    pub(super) fn distinct(&mut self, quality: Quality, objects: Objects) -> String {
        // "The number of differently named lands you control": names are counted as an
        // adjective of the objects, not as a quality among them.
        if quality == Quality::Name && !are_rooms(objects) {
            let objects = self.counted_objects(objects);
            return format!("the number of differently named {objects}");
        }
        // The pairs are counted among the objects that have one.
        if quality == Quality::ColorPair {
            let objects = self.counted_objects(objects);
            return format!(
                "the number of different color pairs among {objects} that are exactly two colors"
            );
        }
        // A Room has the names of its unlocked doors alone, and Oracle text says so.
        if quality == Quality::Name {
            return format!(
                "the number of different names among unlocked doors of {}",
                self.counted_objects(objects)
            );
        }
        let quality = match quality {
            Quality::CardType => "card types",
            Quality::PermanentType => "permanent types",
            Quality::BasicLandType => "basic land types",
            Quality::CreatureType => "creature types",
            Quality::Color => "colors",
            Quality::Power => "different powers",
            Quality::Name => "different names",
            Quality::CounterKind => "different kinds of counters",
            Quality::Controller => "different controllers",
            Quality::ManaValue => "mana values",
            Quality::ManaCost => "different mana costs",
            Quality::PlaneswalkerType => "planeswalker types",
            Quality::ColorPair => "different color pairs",
        };
        format!(
            "the number of {quality} among {}",
            self.counted_objects(objects)
        )
    }
}

/// The names of `keywords` in the order that a long list of abilities to look for prints them:
/// flying and the two kinds of strike, and then the rest by name.
fn listed_abilities(keywords: Keywords) -> Vec<String> {
    let mut names = keyword_names(keywords);
    names.sort_by_key(|name| {
        let first = ["flying", "first strike", "double strike"];
        let rank = first.iter().position(|first| first == name);
        (rank.unwrap_or(first.len()), name.clone())
    });
    names
}

/// Whether `objects` are the permanents a filter of Rooms accepts, such as the Rooms you
/// control.
pub(in crate::render) fn are_rooms(objects: Objects) -> bool {
    let Objects::All {
        zone: Zone::Battlefield,
        filter,
    } = objects
    else {
        return false;
    };
    let room = |part: &Filter| *part == Filter::Subtype(Subtype::Room);
    room(&filter) || (filter.conjunction()).is_some_and(|parts| parts.iter().any(room))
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
        | Quality::PermanentType
        | Quality::BasicLandType
        | Quality::CreatureType
        | Quality::Color
        | Quality::CounterKind
        | Quality::ColorPair
        | Quality::ManaValue
        | Quality::ManaCost
        | Quality::PlaneswalkerType => None,
    }
}
