//! "If you own a card named Hedron Alignment in exile, in your hand, in your graveyard, and on the
//! battlefield": one quality asked of a card in each of several zones.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{list, with_article};
use crate::effect::{Amount, Comparison, Condition, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

const YOU_OWN: Filter = Filter::Owned(&Players::You);
const A_CARD: Filter = Filter::Not(&Filter::Token);

impl Ctx {
    /// "You own [a card] in exile, in your hand, in your graveyard, and on the battlefield", if
    /// each of two or more `conditions` asks for a card you own of the same quality in a zone.
    pub(super) fn owns_in_each_zone(&mut self, conditions: &[Condition]) -> Option<String> {
        let owned: Vec<(Zone, Filter)> = (conditions.iter())
            .map(|&condition| a_card_you_own(condition))
            .collect::<Option<_>>()?;
        let (_, quality) = *owned.first()?;
        if owned.len() < 2 || owned.iter().any(|&(_, other)| other != quality) {
            return None;
        }
        let zones: Vec<String> = (owned.iter())
            .map(|&(zone, _)| where_you_own_it(zone).map(str::to_owned))
            .collect::<Option<_>>()?;
        let kind = Kind::Card(None);
        let card = with_article(&self.noun(quality, kind).singular(kind));
        Some(format!("you own {card} {}", list(&zones, "and")))
    }
}

/// The zone and the quality of the card a condition asks you to own there, if it does. A card in a
/// hand, a library or a graveyard is its owner's (see CR 400.3), so only a filter of exile or of the
/// battlefield says whose it is. On the battlefield it also says that a token is no card.
fn a_card_you_own(condition: Condition) -> Option<(Zone, Filter)> {
    let Condition::Compare(Amount::Count(&objects), Comparison::AtLeast, Amount::Fixed(1)) =
        condition
    else {
        return None;
    };
    match objects {
        Objects::InZoneOf {
            zone: zone @ (Zone::Hand | Zone::Library | Zone::Graveyard),
            players: Players::You,
            filter,
        } => Some((zone, filter)),
        Objects::All {
            zone: Zone::Exile,
            filter: Filter::All(&[quality, YOU_OWN]),
        } => Some((Zone::Exile, quality)),
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[quality, YOU_OWN, A_CARD]),
        } => Some((Zone::Battlefield, quality)),
        _ => None,
    }
}

/// Where a card you own is: "in your hand". `None` of a zone no such list names.
const fn where_you_own_it(zone: Zone) -> Option<&'static str> {
    match zone {
        Zone::Exile => Some("in exile"),
        Zone::Hand => Some("in your hand"),
        Zone::Graveyard => Some("in your graveyard"),
        Zone::Library => Some("in your library"),
        Zone::Battlefield => Some("on the battlefield"),
        _ => None,
    }
}
