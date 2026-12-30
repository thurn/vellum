//! Naming every object of a zone that passes a filter: "all creatures", "each artifact and
//! creature", and what an effect that lasts for a time says of a group.

use super::super::Ctx;
use super::super::filters::{Kind, is_bare_subject};
use super::super::references::mentions_owner;
use super::super::words::{plural, zone_name};
use super::super::zone_moves::put_there;
use crate::Types;
use crate::effect::{Amount, Objects};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// Every object in `zone` that passes `filter`: "all creatures", "all artifacts and
    /// enchantments", "all creature cards in all graveyards". Oracle text says "each" of
    /// permanents whose mana value is compared with an amount the effect works out: "each
    /// artifact, creature, and enchantment with mana value less than or equal to the amount of
    /// {E} paid this way".
    pub(in crate::render) fn all_objects(&mut self, zone: Zone, filter: Filter) -> String {
        // "All creatures with power greater than target creature's power" compares with a target,
        // which needs no "where X is" that would follow one creature at a time.
        let counted = (filter.reads_amount())
            .is_some_and(|amount| !matches!(amount, Amount::Power(Objects::Target(_))));
        if zone == Zone::Battlefield && (counted || self.says_each()) {
            return format!("each {}", self.every_object(zone, filter, false));
        }
        format!("all {}", self.every_object(zone, filter, true))
    }

    /// The subject of a continuous or temporary modification: bare plural when `objects`
    /// is a battlefield set restricted beyond its card type, subtype, or chosen value
    /// ("creatures you control", "black creatures", "attacking creatures", "nonblack
    /// creatures"), and [`Ctx::objects`] otherwise ("all creatures", "all Sliver
    /// creatures").
    pub(in crate::render) fn modified_objects(&mut self, objects: Objects) -> String {
        if let Some(said) = self.this_and_group(objects) {
            return said;
        }
        if let Some(said) = self.all_for_now(objects) {
            return said;
        }
        if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = objects
            && filter.reads_amount().is_none()
            && !self.says_each()
            && (is_bare_subject(filter) || names_creature_type(filter))
        {
            return self.every_object(Zone::Battlefield, filter, true);
        }
        // "Each other creature you control that's a Zombie or Mutant", where the card says each.
        if !self.says_each()
            && let Some(said) = self.others_together(objects)
        {
            return said;
        }
        self.objects(objects)
    }

    /// "All other creatures get -1/-1 until end of turn" and "all non-Zombie creatures":
    /// what an effect that ends with the turn does to every permanent no player is named for.
    fn all_for_now(&mut self, objects: Objects) -> Option<String> {
        // A spell's fixed change to "non-Elf creatures" says no "all"; a trigger's does,
        // and so does a change by X.
        let varies = self.lasts_turn?;
        let (other, filter) = if let Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) = objects
            // "Whenever this creature attacks, each other attacking creature gets".
            && (self.trigger).is_none_or(|t| t.event != crate::TriggerEvent::Attacks)
        {
            ("other ", filter)
        } else if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = objects
            && says_not(filter)
            && (varies || self.trigger.is_some())
        {
            ("", filter)
        } else {
            return None;
        };
        if mentions_owner(filter) || filter.reads_amount().is_some() {
            return None;
        }
        // "Other Orc creatures get +1/+1": a creature type's creatures take no "all".
        if names_creature_type(filter) {
            return None;
        }
        let noun = self.every_object(Zone::Battlefield, filter, true);
        Some(format!("all {other}{noun}"))
    }

    pub(in crate::render) fn every_object(
        &mut self,
        zone: Zone,
        filter: Filter,
        plural_objects: bool,
    ) -> String {
        let kind = Kind::of_zone(zone);
        let noun = self.noun(filter, kind);
        let place = match (zone, mentions_owner(filter)) {
            (Zone::Battlefield | Zone::Stack, _) | (_, true) => String::new(),
            // "Creature cards in your graveyard" says where they are.
            (Zone::Graveyard, false) if names_owner_of_cards(filter) => String::new(),
            (zone, false) => format!(" in all {}", plural(zone_name(zone))),
        };
        let put_there = put_there(filter, plural_objects)
            .map_or_else(String::new, |put_there| format!(" {put_there}"));
        let noun_text = if plural_objects {
            noun.every(kind, true)
        } else {
            noun.each_one(kind)
        };
        format!("{noun_text}{place}{put_there}")
    }
}

/// Whether `filter` says whose the cards are ([`Filter::Owned`]), which in a graveyard names the
/// graveyard.
fn names_owner_of_cards(filter: Filter) -> bool {
    if let Filter::All(parts) = filter {
        parts.iter().any(|&part| names_owner_of_cards(part))
    } else {
        matches!(filter, Filter::Owned(_))
    }
}

/// Whether `filter` leaves out a type or a subtype: "nonartifact", "non-Zombie".
fn says_not(filter: Filter) -> bool {
    if let Filter::All(parts) = filter {
        parts.iter().any(|&part| says_not(part))
    } else if let Filter::Not(inner) = filter {
        matches!(
            *inner,
            Filter::Types(_) | Filter::SubtypeWord(_) | Filter::Supertypes(_)
        )
    } else {
        false
    }
}

/// Whether `filter` is the creatures of one creature type, which Oracle text calls "Goblin
/// creatures" without "all". Slivers are the type whose cards say "All Sliver creatures".
fn names_creature_type(filter: Filter) -> bool {
    matches!(
        filter,
        Filter::All(&[Filter::SubtypeWord(word), Filter::Types(Types::CREATURE)]
            | &[Filter::Types(Types::CREATURE), Filter::SubtypeWord(word)])
            if word.read(&crate::Words::NONE).name() != "Sliver"
    )
}
