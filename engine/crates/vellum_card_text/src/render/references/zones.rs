//! Objects named by where they are: "each nonland card in your graveyard", every object a
//! filter accepts wherever it is.

use super::super::Ctx;
use super::super::filters::{Kind, zone_name, zone_of};
use super::super::zone_moves::put_there;
use crate::effect::{Objects, Players};
use crate::filter::{Filter, SharedQuality};
use crate::ids::Zone;
use crate::target::TargetKind;

impl Ctx {
    /// Every object a filter accepts, wherever it is, or "each nonland card in your graveyard"
    /// for an effect on the cards of one zone.
    pub(super) fn everywhere(&mut self, filter: Filter) -> String {
        if zone_of(filter).is_some() {
            let card = Kind::Card(zone_of(filter));
            return format!("each {}", self.noun(filter, card).singular(card));
        }
        let card = Kind::Card(None);
        let cards = self.noun(filter, card).plural(card);
        let spells = self.noun(filter, Kind::Spell).plural(Kind::Spell);
        let permanents = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        format!("all {cards} that aren't on the battlefield, {spells}, and {permanents}")
    }

    /// A player's whole zone or the matching cards in it, or the permanents they control:
    /// "creatures target player controls".
    pub(super) fn objects_in_zone(
        &mut self,
        zone: Zone,
        players: Players,
        filter: Filter,
    ) -> String {
        if zone == Zone::Battlefield {
            // "All lands that player controls that could produce any type of mana that land could
            // produce."
            if let Filter::All(
                [
                    first,
                    Filter::SharesOneOf([SharedQuality::ManaCouldProduce], Objects::TriggeredOn),
                ],
            ) = filter
            {
                let kind = Kind::Permanent;
                let noun = self.noun(*first, kind).plural(kind);
                let land = self.that_noun(*first);
                return format!(
                    "{noun} {} that could produce any type of mana {land} could produce",
                    self.controls(players, true)
                );
            }
            let noun = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
            return format!("{noun} {}", self.controls(players, true));
        }
        let owner = self.possessive(players);
        let zone = zone_name(zone);
        if filter == Filter::Any {
            return format!("{owner} {zone}");
        }
        if let Some(put_there) = put_there(filter, true) {
            let kind = Kind::Card(Some(Zone::Graveyard));
            let cards = self.noun(filter, kind).plural(kind);
            return format!("{cards} in {owner} {zone} {put_there}");
        }
        let kind = Kind::Card(None);
        let cards = self.noun(filter, kind).plural(kind);
        format!("{cards} in {owner} {zone}")
    }

    /// "Exile all noncreature, nonland cards from that player's hand and graveyard": the same
    /// cards of the same players, in two zones off the battlefield.
    pub(in crate::render) fn exile_from_two_zones(&mut self, objects: Objects) -> Option<String> {
        let Objects::And(
            &Objects::InZoneOf {
                zone: first,
                players,
                filter,
            },
            &Objects::InZoneOf {
                zone: second,
                players: others,
                filter: other,
            },
        ) = objects
        else {
            return None;
        };
        if players != others
            || filter != other
            || first == Zone::Battlefield
            || second == Zone::Battlefield
        {
            return None;
        }
        let kind = Kind::Card(None);
        let cards = self.noun(filter, kind).plural(kind);
        self.plural = true;
        // "Exile all cards from all opponents' hands and graveyards": the zones of them all.
        if *players == Players::EachOpponent {
            return Some(format!(
                "exile all {cards} from all opponents' {}s and {}s",
                zone_name(first),
                zone_name(second)
            ));
        }
        let owner = self.possessive(*players);
        Some(format!(
            "exile all {cards} from {owner} {} and {}",
            zone_name(first),
            zone_name(second)
        ))
    }

    /// Whether the target is one card in a graveyard that the text has named, so that it is
    /// "that card" next.
    pub(super) fn named_graveyard_card(&self, n: crate::SpecIx) -> bool {
        self.mentioned.get(n.index()) == Some(&true)
            && self
                .targets
                .get(n.index())
                .is_some_and(|spec| spec.kind == TargetKind::GraveyardCard && !spec.several())
    }
}

/// Whether the filter says whose zone a card is in, so the zone is said with it.
pub(in crate::render) fn mentions_owner(filter: Filter) -> bool {
    if let Filter::Whose(_) = filter {
        true
    } else if let Filter::All(filters) = filter {
        filters.iter().any(|&f| mentions_owner(f))
    } else {
        false
    }
}
