//! What a card that has an Adventure is called where [`Filter::HasAdventure`] is one part of what
//! the text says: "target card you own in exile that has an Adventure", "cards in your graveyard
//! that are instant cards, sorcery cards, and/or have an Adventure". Also a permission to cast a card
//! as its Adventure.

use super::{Ctx, Kind, TargetKind, TargetSpec};
use crate::Duration;
use crate::effect::{Amount, Comparison, Condition, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::render::words::{duration_suffix, types};
use std::fmt::Write as _;

const YOU_OWN: Filter = Filter::Owned(&Players::You);

/// The card types of [`Objects::And`] of the cards you own in exile and the cards in your
/// graveyard, where each set is the cards of those types or with an Adventure.
fn owned_in_exile_and_graveyard(objects: Objects) -> Option<crate::Types> {
    let Objects::And(
        &Objects::All {
            zone: Zone::Exile,
            filter: Filter::All(&[YOU_OWN, exiled]),
        },
        &Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: &Players::You,
            filter: buried,
        },
    ) = objects
    else {
        return None;
    };
    match buried {
        Filter::AnyOf([Filter::Types(set), Filter::HasAdventure]) if exiled == buried => Some(*set),
        _ => None,
    }
}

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

    /// "You own a card in exile that has an Adventure", or "an opponent owns a card in exile".
    pub(in crate::render) fn owns_in_exile(condition: Condition) -> Option<String> {
        let Condition::Compare(
            Amount::Count(Objects::All {
                zone: Zone::Exile,
                filter,
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ) = condition
        else {
            return None;
        };
        if matches!(filter, Filter::All([YOU_OWN, Filter::HasAdventure])) {
            Some("you own a card in exile that has an Adventure".to_owned())
        } else if matches!(filter, Filter::Owned(Players::EachOpponent)) {
            Some("an opponent owns a card in exile".to_owned())
        } else {
            None
        }
    }

    /// "Cards in your graveyard that are instant cards, sorcery cards, and/or have an Adventure":
    /// cards of some types or with an Adventure, each counted once.
    pub(in crate::render) fn types_or_adventures(&mut self, objects: Objects) -> Option<String> {
        if let Some(set) = owned_in_exile_and_graveyard(objects) {
            let cards = types(set).iter().fold(String::new(), |mut said, each| {
                let _ = write!(said, "are {each} cards, ");
                said
            });
            return Some(format!(
                "cards you own in exile and in your graveyard that {cards}and/or have an Adventure"
            ));
        }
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

    /// "Card you own in exile and in your graveyard that's an instant card, a sorcery card, or
    /// a card that has an Adventure", one of them as "for each" counts it.
    pub(in crate::render) fn one_in_exile_or_graveyard(objects: Objects) -> Option<String> {
        let set = owned_in_exile_and_graveyard(objects)?;
        let cards = types(set).iter().fold(String::new(), |mut said, each| {
            let article = if each.starts_with(['a', 'e', 'i']) {
                "an"
            } else {
                "a"
            };
            let _ = write!(said, "{article} {each} card, ");
            said
        });
        Some(format!(
            "card you own in exile and in your graveyard that's {cards}or a card that has an \
             Adventure"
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

    /// "You may cast it from your graveyard as an Adventure until the end of your next turn". A card
    /// that is in your graveyard is one you own, so that part of the filter says nothing more.
    pub(in crate::render) fn cast_as_an_adventure(
        &mut self,
        player: Players,
        cards: Objects,
        duration: Duration,
    ) -> String {
        let what = if let Objects::Matching(
            Objects::TriggeredOnIn(Zone::Graveyard),
            Filter::Owned(Players::You),
        ) = cards
        {
            format!(
                "{} from your graveyard",
                self.objects(Objects::TriggeredOnIn(Zone::Graveyard))
            )
        } else {
            self.taken_from(cards)
        };
        let suffix = duration_suffix(duration, &self.this);
        self.may = true;
        self.clause(player, ("cast", "casts"), |_| {
            format!("{what} as an Adventure{suffix}")
        })
    }
}
