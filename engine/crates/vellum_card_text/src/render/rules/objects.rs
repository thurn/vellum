//! The words of what an effect says of a group of permanents or one of them: that it can attack
//! despite defender, is goaded or becomes prepared.

use super::super::Ctx;
use super::super::filters::Kind;
use crate::Zone;
use crate::effect::Objects;
use crate::filter::Filter;
use crate::{Players, Types};

impl Ctx {
    /// A group of permanents without its "all": "creatures your opponents control".
    pub(super) fn group(&mut self, objects: Objects) -> String {
        let objects = self.objects(objects);
        (objects.strip_prefix("all ").map(str::to_owned)).unwrap_or(objects)
    }

    /// "Enchanted creature can attack as though it had haste." and "All creatures can attack
    /// your opponents and planeswalkers your opponents control as though those creatures had
    /// haste."
    pub(in crate::render) fn attack_as_though_hasty(
        &mut self,
        objects: Objects,
        defenders: Option<Players>,
    ) -> String {
        let all = matches!(
            objects,
            Objects::All {
                filter: Filter::Types(Types::CREATURE),
                ..
            }
        );
        let subject = if all {
            "all creatures".to_owned()
        } else {
            self.objects(objects)
        };
        let plural = all || self.is_plural(objects);
        let Some(defenders) = defenders else {
            let pronoun = if plural { "they" } else { "it" };
            return format!("{subject} can attack as though {pronoun} had haste");
        };
        let who = if defenders == Players::EachOpponent {
            "your opponents".to_owned()
        } else {
            self.player(defenders)
        };
        let those = if plural {
            "those creatures"
        } else {
            "that creature"
        };
        format!(
            "{subject} can attack {who} and planeswalkers {who} control as though {those} had haste"
        )
    }

    /// "[Creature] can attack[when] as though it didn't have defender": `when` is `""` of a
    /// static ability ("Each creature you control can attack as though it didn't have
    /// defender.") and `" this turn"` of a one-shot rule change ("This creature can attack
    /// this turn as though it didn't have defender.").
    pub(in crate::render) fn attack_despite_defender(
        &mut self,
        objects: Objects,
        when: &str,
    ) -> String {
        let (subject, pronoun) = if let Objects::All { zone, filter } = objects {
            let kind = super::super::filters::Kind::of_zone(zone);
            // "Modified creatures you control can attack as though they didn't have
            // defender": a creature quality in front of the noun is worded as a plural
            // group, while "each creature you control" has none.
            if matches!(filter, Filter::All(parts) if parts.contains(&Filter::Modified)) {
                (self.noun(filter, kind).plural(kind), "they")
            } else {
                (
                    format!("each {}", self.noun(filter, kind).singular(kind)),
                    "it",
                )
            }
        } else {
            let pronoun = if self.is_plural(objects) {
                "they"
            } else {
                "it"
            };
            (self.objects(objects), pronoun)
        };
        format!("{subject} can attack{when} as though {pronoun} didn't have defender")
    }

    /// Renders goading ([`Effect::Goad`](crate::Effect::Goad)): "goad target creature".
    pub(in crate::render) fn goad(&mut self, objects: Objects) -> String {
        // "Goad each creature target player controls": each permanent is goaded.
        if let Objects::InZoneOf {
            zone: Zone::Battlefield,
            players,
            filter,
        } = objects
        {
            let noun = self.noun(filter, Kind::Permanent).each_one(Kind::Permanent);
            return format!("goad each {noun} {}", self.controls(*players, true));
        }
        let lead = self.per_lead(objects);
        let goaded = self.objects(objects);
        // A later instruction on the same targets says "them", after the lead was said.
        let lead = if goaded.contains("target ") {
            lead
        } else {
            String::new()
        };
        format!("{lead}goad {goaded}")
    }

    /// Renders a change to a permanent's prepared designation.
    pub(in crate::render) fn set_prepared(&mut self, objects: Objects, prepared: bool) -> String {
        let verb = ["becomes", "become"][usize::from(self.is_plural(objects))];
        let designation = if prepared { "prepared" } else { "unprepared" };
        format!("{} {verb} {designation}", self.objects(objects))
    }
}
