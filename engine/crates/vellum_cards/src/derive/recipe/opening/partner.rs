//! The implemented cards a script casts to meet a filter.

use vellum_card::{CardDef, Filter, Seat, Types};
use vellum_engine::Zone;
use vellum_engine::card::AbilityKind;

use super::{matches, players};
use crate::derive::candidates::{self, Candidates, Question, Reading};
use crate::{CARDS, props};

/// What [`matches`] answers, of the cards of `pool`.
fn ask(pool: &Candidates, filter: Filter, owner: Seat, zone: Zone) -> Question {
    let alike = |part| match part {
        Filter::Whose(whose) | Filter::Owned(whose) => Some(Some(players(*whose).contains(&owner))),
        _ => None,
    };
    let reading = Reading {
        zone,
        tapped: false,
        alike: &alike,
        unknown_is_no: true,
    };
    pool.ask(filter, reading)
}

/// The partner cards other than `def` that [`matches`] accepts.
pub(in crate::derive::recipe) fn matching_partners(
    def: &CardDef,
    filter: Filter,
    owner: Seat,
    zone: Zone,
) -> impl Iterator<Item = &'static CardDef> {
    let cards = candidates::partners();
    let question = ask(cards, filter, owner, zone);
    let name = def.name;
    cards
        .accepted(question)
        .filter(move |card| card.name != name)
}

/// Whether casting `card` asks for no target, so a script can cast it in any position.
pub(in crate::derive) fn needs_no_target(card: &CardDef) -> bool {
    card.front()
        .abilities
        .iter()
        .all(|a| a.kind() != AbilityKind::Spell || a.targets().is_empty())
}

/// A [`cast_partner`] for a script that casts it and aims at nothing. The first card of the
/// pool that `filter` accepts may need a target the position lacks, and then is never cast.
pub(in crate::derive) fn unaimed_partner(
    def: &CardDef,
    player: Seat,
    filter: Filter,
) -> Option<&'static str> {
    let first = cast_partner(def, player, filter, Zone::Stack)?;
    if CARDS.get(first).is_some_and(needs_no_target) {
        return Some(first);
    }
    let untargeted = matching_partners(def, filter, player, Zone::Stack).find(|card| {
        let face = card.front();
        !face.types.contains(Types::LAND)
            && face.has_mana_cost
            && face.cost.mana_value() <= 5
            && face.cost.x == 0
            && face.cast_condition.is_none()
            && face.additional_cost.is_empty()
            && !face.is_legendary_spell()
            && needs_no_target(card)
    });
    untargeted.map(|card| card.name).or(Some(first))
}

pub(in crate::derive) fn cast_partner(
    def: &CardDef,
    player: Seat,
    filter: Filter,
    zone: Zone,
) -> Option<&'static str> {
    // Try the simple props first. Use the implemented pool for a printed restriction none
    // of them fits, such as legendary or enchantment, preferring a spell without an Aura
    // target, X cost, cast condition or additional cost that could block casting.
    let practice = [
        props::VANILLA,
        props::SORCERY,
        props::REGENERATION,
        props::EQUIPMENT,
        props::FLIER,
    ];
    let fits = |partner: &&CardDef| {
        let face = partner.front();
        !face.types.contains(Types::LAND)
            // A card with no mana cost, such as Evermind, can't be cast (see CR 118.6).
            && face.has_mana_cost
            && (zone != Zone::Battlefield
                || !face.types.intersects(Types::INSTANT.union(Types::SORCERY)))
            && face.cost.mana_value() <= 5
            && matches(filter, partner, player, zone)
    };
    let simple = |partner: &&CardDef| {
        let face = partner.front();
        !face
            .subtypes
            .read(&vellum_card::words::Words::NONE)
            .contains(vellum_card::Subtype::Aura)
            && face.cast_condition.is_none()
            && !face.is_legendary_spell()
            && face.additional_cost.is_empty()
            && face.cost.x == 0
    };
    practice
        .into_iter()
        .filter_map(|prop| CARDS.get(prop.card))
        .find(|prop| prop.name != def.name && fits(prop))
        .or_else(|| {
            let partners = || matching_partners(def, filter, player, zone).filter(fits);
            partners().find(simple).or_else(|| partners().next())
        })
        .map(|partner| partner.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The partners a filter finds are those that [`matches`] accepts, which counts a part that
    /// a printing cannot answer as a "no", so that its opposite is a "yes".
    #[test]
    fn matching_partners_are_those_that_match() {
        let def = CARDS.get(props::VANILLA.card).unwrap();
        let unknown = Filter::OneOf(&vellum_card::Objects::This);
        let yours = Filter::Whose(&vellum_card::Players::You);
        let parts = [
            unknown,
            Filter::Not(&const { Filter::OneOf(&vellum_card::Objects::This) }),
            yours,
            Filter::InZone(Zone::Stack),
            Filter::Types(Types::ENCHANTMENT),
        ];
        for part in parts {
            for filter in [
                part,
                Filter::All(Vec::leak(vec![Filter::Types(Types::CREATURE), part])),
                Filter::AnyOf(Vec::leak(vec![Filter::Types(Types::LAND), part])),
            ] {
                for (owner, zone) in [(Seat::P0, Zone::Stack), (Seat::P1, Zone::Battlefield)] {
                    let found = matching_partners(def, filter, owner, zone);
                    let read = (crate::derive::partner_cards().iter())
                        .filter(|card| card.name != def.name && matches(filter, card, owner, zone));
                    assert!(
                        found.map(|card| card.name).eq(read.map(|card| card.name)),
                        "{filter:?} in {zone:?}"
                    );
                }
            }
        }
    }
}
