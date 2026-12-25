//! What a card that has an Adventure is called where [`Filter::HasAdventure`] is one part of what
//! the text says: "target card you own in exile that has an Adventure", "cards in your graveyard
//! that are instant cards, sorcery cards, and/or have an Adventure".

use super::{Ctx, Kind, TargetKind, TargetSpec};
use crate::effect::{Amount, Comparison, Condition, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::render::words::types;

const YOU_OWN: Filter = Filter::Owned(&Players::You);

/// "Target card you own in exile that has an Adventure" and "target card you don't own in exile
/// that has an Adventure".
pub(super) fn target_in_exile(spec: TargetSpec) -> Option<String> {
    let Filter::All(&[whose, Filter::HasAdventure]) = spec.filter else {
        return None;
    };
    let own = if whose == YOU_OWN {
        "own"
    } else if whose == Filter::Not(&YOU_OWN) {
        "don't own"
    } else {
        return None;
    };
    let plain = spec == TargetSpec::one(TargetKind::ExiledCard, spec.filter);
    plain.then(|| format!("target card you {own} in exile that has an Adventure"))
}

impl Ctx {
    /// Whether `objects` is a target that must be a card in exile its chooser owns, which goes "to
    /// your hand".
    pub(in crate::render) fn own_exiled_target(&self, objects: Objects) -> bool {
        let Objects::Target(spec) = objects else {
            return false;
        };
        (self.targets.get(spec.index())).is_some_and(|target| {
            target.kind == TargetKind::ExiledCard
                && matches!(target.filter, Filter::All(parts) if parts.contains(&YOU_OWN))
        })
    }

    /// "You own a card in exile that has an Adventure".
    pub(in crate::render) fn owns_in_exile(condition: Condition) -> Option<String> {
        let Condition::Compare(
            Amount::Count(Objects::All {
                zone: Zone::Exile,
                filter: Filter::All([YOU_OWN, Filter::HasAdventure]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ) = condition
        else {
            return None;
        };
        Some("you own a card in exile that has an Adventure".to_owned())
    }

    /// "Cards in your graveyard that are instant cards, sorcery cards, and/or have an Adventure":
    /// cards of some types or with an Adventure, each counted once.
    pub(in crate::render) fn types_or_adventures(&mut self, objects: Objects) -> Option<String> {
        let Objects::InZoneOf {
            zone,
            players,
            filter: Filter::AnyOf([Filter::Types(set), Filter::HasAdventure]),
        } = objects
        else {
            return None;
        };
        let cards = types(*set).iter().fold(String::new(), |mut said, each| {
            said.push_str(each);
            said.push_str(" cards, ");
            said
        });
        let owner = self.possessive(*players);
        let zone = super::zone_name(zone);
        Some(format!(
            "cards in {owner} {zone} that are {cards}and/or have an Adventure"
        ))
    }

    /// "Put all cards that have an Adventure from among the milled cards into your hand".
    pub(in crate::render) fn put_milled_into_hand(&mut self, objects: Objects) -> Option<String> {
        let Objects::Matching(&Objects::Milled, filter) = objects else {
            return None;
        };
        let kind = Kind::Card(None);
        let cards = self.noun(filter, kind).every(kind, true);
        Some(format!(
            "put all {cards} from among the milled cards into your hand"
        ))
    }
}
