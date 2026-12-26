//! The implemented cards a script casts to meet a filter.

use vellum_card::{CardDef, Filter, Seat, Types};
use vellum_engine::Zone;
use vellum_engine::card::AbilityKind;

use super::matches;
use crate::derive::searches::Searches;
use crate::{CARDS, props};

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
    static SEARCHES: Searches<(Filter, Seat), &'static str> = Searches::new();
    let first = cast_partner(def, player, filter, Zone::Stack)?;
    if CARDS.get(first).is_some_and(needs_no_target) {
        return Some(first);
    }
    let untargeted = SEARCHES.first(
        (filter, player),
        crate::derive::partner_cards(),
        |card| {
            let face = card.front();
            (!face.types.contains(Types::LAND)
                && face.has_mana_cost
                && face.cost.mana_value() <= 5
                && face.cost.x == 0
                && face.cast_condition.is_none()
                && face.additional_cost.is_empty()
                && !face.is_legendary_spell()
                && needs_no_target(card)
                && matches(filter, card, player, Zone::Stack))
            .then_some(card.name)
        },
        |&name| name != def.name,
    );
    untargeted.or(Some(first))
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
        .map(|partner| partner.name)
        .or_else(|| {
            static SEARCHES: Searches<(Filter, Seat, Zone, bool), &'static str> = Searches::new();
            [true, false].into_iter().find_map(|plain| {
                SEARCHES.first(
                    (filter, player, zone, plain),
                    crate::derive::partner_cards(),
                    |card| (fits(&card) && (!plain || simple(&card))).then_some(card.name),
                    |&name| name != def.name,
                )
            })
        })
}
