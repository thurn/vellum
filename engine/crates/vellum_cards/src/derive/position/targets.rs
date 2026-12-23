//! Positions that tell apart what a target filter accepts: one with a candidate for each
//! alternative alone, and one with no candidate at all.
//!
//! A filter such as "artifact or enchantment" meets a definition that drops one alternative
//! only where a play targets an object of that alternative and no other: an enchantment that
//! is no artifact. A required target meets a definition that makes it optional only where
//! nothing can be targeted. Only a target the card says may be left unchosen allows a spell
//! with none ([CR 115.6]): "A spell or ability that requires targets may allow zero targets to
//! be chosen."
//!
//! [CR 115.6]: https://yawgatog.com/resources/magic-rules/#R1156

use vellum_card::{Filter, Seat, Types, Zone};
use vellum_engine::CardTable;
use vellum_engine::card::CardDef;
use vellum_scenario::{Action, Assertion, P0, Permanent, Scenario};

use super::partners::{self, matches, printed};
use super::{Place, early, interaction_cards, leak};

/// The position `start` with a candidate of its own for each alternative of each target filter
/// of `def`, or `None` where every alternative has one already or the card is a mana source.
pub(in crate::derive) fn with_exclusive_partners(
    def: &'static CardDef,
    place: Place,
    start: &Scenario,
) -> Option<Scenario> {
    if matches!(place, Place::Mana(..)) {
        return None;
    }
    let (mut battlefield, mut graveyards) = zones(start);
    if !partners::add_exclusive(def, &mut battlefield, &mut graveyards, early(def, place)) {
        return None;
    }
    Some(with_zones(start, battlefield, graveyards))
}

/// The position `start` with every object a target filter of `def` might accept taken away,
/// and a near miss of each "all of" in its place, or `None` where nothing was taken away, or
/// where player 0's mana or the card itself would be. Only for the card in hand, cast, or on
/// the battlefield, activated.
pub(in crate::derive) fn without_targets(
    def: &'static CardDef,
    place: Place,
    start: &Scenario,
) -> Option<Scenario> {
    if !matches!(place, Place::Hand | Place::Battlefield(_)) {
        return None;
    }
    let filters = partners::target_filters(def);
    if filters.is_empty() {
        return None;
    }
    let candidate = |seat: Seat, permanent: Permanent, zone: Zone| {
        let Some(card) = crate::CARDS.get(permanent.card) else {
            // A token the card made, which a starting position never holds.
            return true;
        };
        let face = card.face(permanent.face);
        filters.iter().any(|&(filter, in_zone, other)| {
            in_zone == zone
                && !(other && permanent.card == def.name)
                && matches(filter, seat, &|part| printed(part, permanent, face, zone))
                    != Some(false)
        })
    };
    let (battlefield, graveyards) = zones(start);
    let mut removed = false;
    let mut kept_battlefield = [Vec::new(), Vec::new()];
    let mut kept_graveyards = [Vec::new(), Vec::new()];
    for seat in [Seat::P0, Seat::P1] {
        for &permanent in &battlefield[seat.index()] {
            if !candidate(seat, permanent, Zone::Battlefield) {
                kept_battlefield[seat.index()].push(permanent);
                continue;
            }
            if permanent.card == def.name {
                return None;
            }
            removed = true;
        }
        for &name in &graveyards[seat.index()] {
            if candidate(seat, Permanent::new(name), Zone::Graveyard) {
                removed = true;
            } else {
                kept_graveyards[seat.index()].push(name);
            }
        }
    }
    let has_land = |board: &[Permanent]| {
        board.iter().any(|p| {
            crate::CARDS
                .get(p.card)
                .is_some_and(|card| card.front().types.contains(Types::LAND))
        })
    };
    if !removed || (has_land(&battlefield[P0.index()]) && !has_land(&kept_battlefield[P0.index()]))
    {
        return None;
    }
    partners::add_near_misses(
        def,
        &mut kept_battlefield,
        &mut kept_graveyards,
        early(def, place),
    );
    Some(with_zones(start, kept_battlefield, kept_graveyards))
}

/// Whether a target of `def` may be left unchosen ("up to one target"), so that a play
/// without any candidate still casts or activates it.
pub(in crate::derive) fn has_optional_target(def: &CardDef) -> bool {
    def.faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .flat_map(crate::derive::instructions)
        .flat_map(|(_, targets)| targets)
        .any(|spec| spec.optional && spec.filter != Filter::Any)
}

/// A scenario's one action for the position `bare`, which [`without_targets`] made from
/// `start`: that player 0 can't cast the card from their hand, or activate its abilities on
/// the battlefield, when they can in `start`. A definition whose required target is made
/// optional casts it all the same. `None` where both positions agree, or where player 0 has
/// no priority to ask at.
pub(in crate::derive) fn unavailable(
    cards: &'static CardTable,
    def: &'static CardDef,
    place: Place,
    start: &Scenario,
    bare: &Scenario,
) -> Option<Action> {
    let available = |available| {
        Action::assert(match place {
            Place::Hand => Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: def.name,
                available,
            },
            _ => Assertion::ActivationAvailable {
                player: P0,
                card: def.name,
                available,
            },
        })
    };
    let holds = |scenario: &Scenario, action: Action| {
        let scenario = Scenario {
            actions: leak(vec![action]),
            ..*scenario
        };
        vellum_scenario::run(cards, &scenario).is_ok()
    };
    (holds(start, available(true)) && holds(bare, available(false))).then(|| available(false))
}

pub(super) fn zones(start: &Scenario) -> ([Vec<Permanent>; 2], [Vec<&'static str>; 2]) {
    let players = &start.setup.players;
    (
        [0, 1].map(|i| players[i].permanents.to_vec()),
        [0, 1].map(|i| players[i].graveyard.to_vec()),
    )
}

/// `start` with these permanents and graveyards, each card they add among its interaction
/// cards.
pub(super) fn with_zones(
    start: &Scenario,
    battlefield: [Vec<Permanent>; 2],
    graveyards: [Vec<&'static str>; 2],
) -> Scenario {
    let (before, before_graveyards) = zones(start);
    let added = battlefield
        .iter()
        .flatten()
        .map(|permanent| permanent.card)
        .filter(|card| !before.iter().flatten().any(|p| p.card == *card))
        .chain(
            graveyards
                .iter()
                .flatten()
                .copied()
                .filter(|card| !before_graveyards.iter().flatten().any(|c| c == card)),
        );
    let interaction = interaction_cards(start.interaction.iter().copied().chain(added));
    let mut scenario = (*start).interaction(leak(interaction));
    for (i, (permanents, graveyard)) in battlefield.into_iter().zip(graveyards).enumerate() {
        scenario.setup.players[i].permanents = leak(permanents);
        scenario.setup.players[i].graveyard = leak(graveyard);
    }
    scenario
}
