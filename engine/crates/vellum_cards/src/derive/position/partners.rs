//! Choose starting permanents whose printed characteristics exercise a definition's filters.

use std::collections::BTreeMap;

use vellum_card::words::Words;
use vellum_card::{
    CardDef, CastingOption, CostAction, CostPart, Face, FaceIx, Filter, Node, Players, Seat, Stat,
    StatValue, Subtype, TargetKind, Types, Zone,
};
use vellum_card::{Condition, CounterKind, Objects};
use vellum_scenario::{P0, P1, Permanent};

use crate::{CARDS, props};

use super::is_permanent;

/// The kind of counter an ability of `face` needs its own permanent to have ("as long as it
/// has a +1/+1 counter on it", unleash's "can't block"), so that the permanent starts with one
/// and the ability applies from the first priority.
pub(super) fn own_counter(face: &Face) -> Option<CounterKind> {
    face.abilities.iter().find_map(|a| match a.condition() {
        Some(&Condition::Is(Objects::This, Filter::WithCounter(Some(kind)))) => Some(kind),
        _ => None,
    })
}

pub(super) fn add(def: &CardDef, battlefield: &mut [Vec<Permanent>; 2], early: bool) -> bool {
    let mut filters = Vec::new();
    let mut children = 0;
    def.filters(&mut |filter| {
        if children > 0 {
            children -= 1;
            return;
        }
        // Both walks visit every part after its parent. Keep the whole filter
        // so a card outside a bound can still meet the surrounding constraints.
        filter.walk(&mut |node| children += usize::from(matches!(node, Node::Filter(_))));
        children -= 1;
        if *filter != Filter::Any && !filters.contains(filter) {
            filters.push(*filter);
        }
    });

    let mut changed = false;
    for filter in filters {
        for seat in sides(filter) {
            let used = |name: &str| {
                battlefield
                    .iter()
                    .any(|board| board.iter().any(|p| p.card == name))
            };
            let added = pair(
                def,
                &battlefield[seat.index()],
                filter,
                seat,
                seat == P0 || !early,
                &used,
            );
            changed |= added.iter().any(Option::is_some);
            battlefield[seat.index()].extend(added.into_iter().flatten());
        }
    }
    changed
}

/// The filter of each target of `def` that a starting object can meet, with the zone its
/// candidates are in and whether the target excludes the source itself (`"another"`).
pub(super) fn target_filters(def: &CardDef) -> Vec<(Filter, Zone, bool)> {
    let mut out = Vec::new();
    let specs = def.faces.iter().flat_map(|face| {
        face.abilities
            .iter()
            .chain(face.grants)
            .flat_map(crate::derive::instructions)
            .flat_map(|(_, targets)| targets)
    });
    for spec in specs {
        let zone = match spec.kind {
            TargetKind::Permanent
            | TargetKind::PermanentOrPlayer
            | TargetKind::SpellOrPermanent => Zone::Battlefield,
            TargetKind::GraveyardCard => Zone::Graveyard,
            _ => continue,
        };
        let entry = (spec.filter, zone, spec.other);
        if spec.filter != Filter::Any && !out.contains(&entry) {
            out.push(entry);
        }
    }
    out
}

/// `parts` with part `i` replaced by `with`, or left out when `with` is `None`, as an "any of"
/// or an "all of" again. A single part left stands alone.
fn rebuilt(parts: &[Filter], i: usize, with: Option<Filter>, any_of: bool) -> Filter {
    let mut parts = parts.to_vec();
    match with {
        Some(with) => parts[i] = with,
        None => {
            parts.remove(i);
        }
    }
    match parts.as_slice() {
        [one] => *one,
        _ if any_of => Filter::AnyOf(super::leak(parts)),
        _ => Filter::All(super::leak(parts)),
    }
}

/// Each filter `filter` becomes when one part of an "any of" or "all of" inside it, reached
/// through other "any of" and "all of" parts only, is rewritten by `rewrite`: given the parts,
/// the index and whether they are alternatives, `None` leaves the filter as it is.
fn rewrites(
    filter: Filter,
    rewrite: &impl Fn(&[Filter], usize, bool) -> Option<Option<Filter>>,
) -> Vec<Filter> {
    let (Filter::AnyOf(parts) | Filter::All(parts)) = filter else {
        return Vec::new();
    };
    let any_of = matches!(filter, Filter::AnyOf(_));
    let mut out = Vec::new();
    for (i, &part) in parts.iter().enumerate() {
        if let Some(with) = rewrite(parts, i, any_of) {
            out.push(rebuilt(parts, i, with, any_of));
        }
        for inner in rewrites(part, rewrite) {
            out.push(rebuilt(parts, i, Some(inner), any_of));
        }
    }
    out
}

/// `filter` with one alternative of an "any of" dropped, for each alternative. An object that
/// `filter` accepts and one of these refuses meets that alternative and no other one, as an
/// artifact that is no enchantment does for "artifact or enchantment". An artifact
/// enchantment meets both, and only an object of each kind shows that the filter reads both.
pub(in crate::derive) fn narrowed(filter: Filter) -> Vec<Filter> {
    rewrites(filter, &|_, _, any_of| any_of.then_some(None))
}

/// A partner that meets only one alternative of an "or", including one
/// nested in a restriction on the object's type or controller.
pub(in crate::derive) fn exclusive_subjects(filter: Filter) -> impl Iterator<Item = Filter> {
    narrowed(filter).into_iter().map(move |reduced| {
        Filter::All(super::leak(vec![
            filter,
            Filter::Not(Box::leak(Box::new(reduced))),
        ]))
    })
}

fn type_other(types: Types) -> Types {
    if types.contains(Types::CREATURE) {
        Types::ARTIFACT
    } else {
        Types::CREATURE
    }
}

/// `filter` with each `Filter::Types` leaf swapped to the neighbour the mutation code uses
/// (`CREATURE` <-> `ARTIFACT`). An object that `filter` accepts and the swapped filter refuses
/// is not an artifact creature or enchantment creature that both filters accept.
pub(in crate::derive) fn type_swapped(filter: Filter) -> Vec<Filter> {
    match filter {
        Filter::Types(types) => vec![Filter::Types(type_other(types))],
        Filter::AnyOf(parts) | Filter::All(parts) => {
            let any_of = matches!(filter, Filter::AnyOf(_));
            parts
                .iter()
                .enumerate()
                .flat_map(|(i, &part)| {
                    type_swapped(part)
                        .into_iter()
                        .map(move |inner| rebuilt(parts, i, Some(inner), any_of))
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

/// `filter` with one part of an "all of" turned into its opposite, or the opposite of a
/// single-leaf filter, so an object one of these accepts is a near miss `filter` refuses.
pub(in crate::derive) fn missed(filter: Filter) -> Vec<Filter> {
    match filter {
        Filter::All(_) | Filter::AnyOf(_) => rewrites(filter, &|parts, i, any_of| {
            (!any_of).then(|| Some(Filter::Not(Box::leak(Box::new(parts[i])))))
        }),
        Filter::Any => Vec::new(),
        Filter::Types(types) => vec![Filter::All(super::leak(vec![
            Filter::Types(type_other(types)),
            Filter::Not(Box::leak(Box::new(filter))),
        ]))],
        _ => vec![Filter::Not(Box::leak(Box::new(filter)))],
    }
}

/// Give each alternative and `Types` leaf of each target filter of `def` a candidate of its own
/// on the battlefield or in a graveyard. Whether anything was added.
pub(super) fn add_exclusive(
    def: &CardDef,
    battlefield: &mut [Vec<Permanent>; 2],
    graveyards: &mut [Vec<&'static str>; 2],
    early: bool,
) -> bool {
    let mut changed = false;
    for (filter, zone, _) in target_filters(def) {
        for narrow in type_swapped(filter).into_iter().chain(narrowed(filter)) {
            let wanted = |seat: Seat, (permanent, face): (Permanent, &Face)| {
                let applies = |filter: Filter| {
                    matches(filter, seat, &|part| printed(part, permanent, face, zone))
                };
                applies(filter) == Some(true) && applies(narrow) == Some(false)
            };
            changed |= add_one(def, battlefield, graveyards, zone, early, filter, &wanted);
        }
    }
    changed
}

/// Give each part of each "all of" and each single-leaf target filter of `def` a starting
/// object that misses it, a near miss that no target filter of `def` in that zone accepts.
/// Whether anything was added.
pub(super) fn add_near_misses(
    def: &CardDef,
    battlefield: &mut [Vec<Permanent>; 2],
    graveyards: &mut [Vec<&'static str>; 2],
    early: bool,
) -> bool {
    let filters = target_filters(def);
    let mut changed = false;
    for &(filter, zone, _) in &filters {
        for miss in missed(filter) {
            let wanted = |seat: Seat, (permanent, face): (Permanent, &Face)| {
                matches(miss, seat, &|part| printed(part, permanent, face, zone)) == Some(true)
                    && !filters.iter().any(|&(other_filter, other_zone, other)| {
                        other_zone == zone
                            && !(other && permanent.card == def.name)
                            && matches(other_filter, seat, &|part| {
                                printed(part, permanent, face, zone)
                            }) != Some(false)
                    })
            };
            changed |= add_one(def, battlefield, graveyards, zone, early, miss, &wanted);
        }
    }
    changed
}

/// Add one object that `wanted` accepts on a side `filter` can see, in `zone`, unless an
/// object there is one already. Whether it added one.
fn add_one(
    def: &CardDef,
    battlefield: &mut [Vec<Permanent>; 2],
    graveyards: &mut [Vec<&'static str>; 2],
    zone: Zone,
    early: bool,
    filter: Filter,
    wanted: &impl Fn(Seat, (Permanent, &Face)) -> bool,
) -> bool {
    let present = |seat: Seat| -> Vec<Permanent> {
        match zone {
            Zone::Battlefield => battlefield[seat.index()].clone(),
            _ => graveyards[seat.index()]
                .iter()
                .map(|&name| Permanent::new(name))
                .collect(),
        }
    };
    let already = sides(filter).any(|seat| {
        present(seat).into_iter().any(|permanent| {
            permanent.card != def.name
                && permanent_card(def, permanent)
                    .is_some_and(|card| wanted(seat, (permanent, card.face(permanent.face))))
        })
    });
    if already {
        return false;
    }
    let used = |name: &str| {
        battlefield
            .iter()
            .any(|board| board.iter().any(|p| p.card == name))
            || graveyards.iter().any(|cards| cards.contains(&name))
    };
    for seat in sides(filter) {
        let can_tap = zone == Zone::Battlefield && (seat == P0 || !early);
        // A token never rests in a graveyard.
        let fits = |&(permanent, face): &(Permanent, &Face)| {
            (zone == Zone::Battlefield || !permanent.token) && wanted(seat, (permanent, face))
        };
        if let Some((permanent, _)) = pick(def, &used, can_tap, fits) {
            match zone {
                Zone::Battlefield => battlefield[seat.index()].push(permanent),
                _ => graveyards[seat.index()].push(permanent.card),
            }
            return true;
        }
    }
    false
}

/// Give each return cost a payment that a name-based script can select. Copies of a basic
/// land may stop being interchangeable after a lead spell taps one of them. A second name
/// also lets the generator exercise different payments when the copies are interchangeable.
pub(super) fn add_return_costs(def: &CardDef, board: &mut Vec<Permanent>) {
    let parts = def.faces.iter().flat_map(|face| {
        face.additional_cost
            .iter()
            .chain(face.casting.iter().flat_map(|option| option.parts()))
    });
    for part in parts {
        let CostPart::Chosen(CostAction::ReturnToHand, chosen) = part else {
            continue;
        };
        let eligible = |&(permanent, face): &(Permanent, &Face)| {
            matches(chosen.filter, P0, &|part| {
                printed(part, permanent, face, Zone::Battlefield)
            }) == Some(true)
        };
        let mut counts = BTreeMap::new();
        for &permanent in board.iter().filter(|p| p.card != def.name) {
            if let Some(card) = permanent_card(def, permanent)
                && eligible(&(permanent, card.face(permanent.face)))
            {
                *counts.entry(permanent.card).or_insert(0) += 1;
            }
        }
        let needed = 2_usize
            .saturating_sub(counts.len())
            .max(usize::from(!counts.values().any(|&count| count == 1)));
        for _ in 0..needed {
            let used = |name: &str| board.iter().any(|p| p.card == name);
            // A name the opponent's permanents share would leave a spell that targets either
            // player's creature with no target a script can name.
            let shared = |name: &str| {
                used(name) || super::OPPONENT_PERMANENTS.iter().any(|p| p.card == name)
            };
            let Some((permanent, _)) =
                pick(def, &shared, true, eligible).or_else(|| pick(def, &used, true, eligible))
            else {
                break;
            };
            board.push(permanent);
        }
    }
}

/// Reuse existing permanents and prefer a contrast of the same type. A creature
/// above a mana value bound is more informative than a land outside the filter.
fn pair(
    def: &CardDef,
    board: &[Permanent],
    filter: Filter,
    seat: Seat,
    can_tap: bool,
    used: &impl Fn(&str) -> bool,
) -> [Option<Permanent>; 2] {
    let known = || {
        board.iter().copied().filter_map(|permanent| {
            let card = permanent_card(def, permanent)?;
            (card.name != def.name).then_some((permanent, card.face(permanent.face)))
        })
    };
    let applies = |(permanent, face): (Permanent, &Face)| {
        matches(filter, seat, &|part| {
            printed(part, permanent, face, Zone::Battlefield)
        })
    };
    let positive = |&card: &(Permanent, &Face)| applies(card) == Some(true);
    let negative = |&card: &(Permanent, &Face)| applies(card) == Some(false);
    let existing = known().find(positive);
    let matching = existing.or_else(|| pick(def, used, can_tap, positive));
    let Some((permanent, face)) = matching else {
        // A pure controller predicate wants an example on the other player's board.
        let contrast = (matches(filter, seat, &|_| None) == Some(false)
            && !known().any(|card| negative(&card)))
        .then(|| pick(def, used, can_tap, negative))
        .flatten()
        .map(|card| card.0);
        return [None, contrast];
    };

    let same_type = |card: &(Permanent, &Face)| card.1.types == face.types && negative(card);
    let contrasting = if known().any(|card| same_type(&card)) {
        None
    } else {
        let used = |name: &str| name == permanent.card || used(name);
        pick(def, &used, can_tap, same_type).or_else(|| {
            if known().any(|card| negative(&card)) {
                return None;
            }
            pick(def, &used, can_tap, negative)
        })
    };
    [
        existing.is_none().then_some(permanent),
        contrasting.map(|card| card.0),
    ]
}

/// An unqualified filter can see both players. A filter for one side gets its pair there,
/// and a controller-only filter also needs a matching object on the other side. Player 1 never
/// controls the source, so "this creature or your Knights" has no partner on that side.
pub(in crate::derive) fn sides(filter: Filter) -> impl Iterator<Item = Seat> {
    let ownership = [Seat::P0, Seat::P1].map(|seat| {
        matches(filter, seat, &|part| {
            (seat == P1 && matches!(part, Filter::OneOf(&Objects::This))).then_some(false)
        })
    });
    let control_only = ownership.iter().all(Option::is_some);
    [Seat::P0, Seat::P1]
        .into_iter()
        .filter(move |seat| control_only || ownership[seat.index()] != Some(false))
}

pub(in crate::derive) fn matches(
    filter: Filter,
    seat: Seat,
    printed: &impl Fn(Filter) -> Option<bool>,
) -> Option<bool> {
    match filter {
        Filter::All(parts) => combine(parts, seat, printed, false),
        Filter::AnyOf(parts) => combine(parts, seat, printed, true),
        Filter::Not(part) => matches(*part, seat, printed).map(|value| !value),
        Filter::Whose(players) | Filter::Owned(players) => match *players {
            Players::You => Some(seat == P0),
            Players::EachOpponent => Some(seat == P1),
            Players::EachPlayer => Some(true),
            Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::Unable
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::EachOther(_)
            | Players::ControllerOf(_)
            | Players::OwnerOf(_)
            | Players::Target(_) => None,
        },
        part => printed(part),
    }
}

fn combine(
    parts: &[Filter],
    seat: Seat,
    printed: &impl Fn(Filter) -> Option<bool>,
    decisive: bool,
) -> Option<bool> {
    let mut known = true;
    for &part in parts {
        match matches(part, seat, printed) {
            Some(value) if value == decisive => return Some(decisive),
            Some(_) => {}
            None => known = false,
        }
    }
    known.then_some(!decisive)
}

/// Starting objects have no text changes or X in a resolving ability. The board
/// fixtures do not start with a stolen card or an object already attached.
pub(in crate::derive) fn printed(
    filter: Filter,
    permanent: Permanent,
    face: &Face,
    zone: Zone,
) -> Option<bool> {
    Some(match filter {
        // A permanent a position starts with is paired with nothing and owned by its controller.
        Filter::Any | Filter::Unpaired | Filter::OwnedByController => true,
        Filter::Types(types) => face.types.intersects(types),
        Filter::Supertypes(types) => face.supertypes.intersects(types),
        Filter::SubtypeWord(word) => {
            face.subtypes
                .read(&Words::NONE)
                .contains(word.read(&Words::NONE))
                || (face.keywords.contains(vellum_card::Keywords::CHANGELING)
                    && word.read(&Words::NONE).card_type() == Types::CREATURE)
        }
        Filter::ColorWords(words) => face.defined_colors().intersects(words.read(&Words::NONE)),
        Filter::Colorless => face.defined_colors().is_empty(),
        Filter::Colored => !face.defined_colors().is_empty(),
        Filter::Multicolored => face.defined_colors().is_multicolored(),
        Filter::Tapped => permanent.tapped,
        Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::HasDealtDamage
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        // A position starts with no permission to cast an exiled card.
        | Filter::Warped
        | Filter::Renowned
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::Modal
        | Filter::CrewedByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::Enchanted { .. }
        // A permanent a position starts with is no spell.
        | Filter::Targets { .. }
        | Filter::Commander => false,
        Filter::Token => permanent.token,
        Filter::HasWarp => face
            .casting
            .iter()
            .any(|option| matches!(option, CastingOption::Warp { .. })),
        Filter::Named(name) => face.name == name,
        Filter::Stat {
            stat,
            cmp,
            value: StatValue::Number(n),
        } => match stat {
            Stat::ManaValue => Some(i64::from(face.cost.mana_value())),
            Stat::Power => face.power.map(i64::from),
            Stat::Toughness => face.toughness.map(i64::from),
        }
        .is_some_and(|have| cmp.holds_wide(have, i64::from(n))),
        Filter::ManaCostIs(costs) => face.has_mana_cost && costs.contains(&face.cost),
        Filter::ManaCostHasX => face.has_mana_cost && face.cost.x > 0,
        Filter::InZone(expected) => zone == expected,
        Filter::Keywords(keywords) => face.keywords.contains(keywords),
        // Another object's colors, the spell's, or the other creatures of its controller.
        Filter::Stat { .. }
        | Filter::GreatestOfController(_)
        | Filter::SameNameAs(_)
        | Filter::AttachedTo(_)
        | Filter::OneOf(_)
        | Filter::SharesColorWithThis
        | Filter::Chosen(_)
        | Filter::SharesCreatureTypeWithThis
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::Not(_)
        | Filter::All(_)
        | Filter::AnyOf(_) => return None,
    })
}

/// A permanent that `filter` accepts, tapped if it must be, whose name `used` refuses, with the
/// player who controls it: player 1 where the filter lets either player control it. For a
/// position that needs one more object an instruction of `source` can take.
pub(in crate::derive) fn candidate(
    source: &CardDef,
    filter: Filter,
    used: &impl Fn(&str) -> bool,
) -> Option<(Seat, Permanent)> {
    let seats: Vec<Seat> = sides(filter).collect();
    seats.into_iter().rev().find_map(|seat| {
        let accepts = |&(permanent, face): &(Permanent, &Face)| {
            matches(filter, seat, &|part| {
                printed(part, permanent, face, Zone::Battlefield)
            }) == Some(true)
        };
        pick(source, used, true, accepts).map(|(permanent, _)| (seat, permanent))
    })
}

/// A creature of `seat`'s that can attack, that `filter` accepts once it does, and whose name
/// `used` refuses.
pub(in crate::derive) fn attacker(
    source: &CardDef,
    seat: Seat,
    filter: Filter,
    used: &impl Fn(&str) -> bool,
) -> Option<Permanent> {
    let accepts = |&(permanent, face): &(Permanent, &Face)| {
        face.types.contains(Types::CREATURE)
            && !face.keywords.contains(vellum_card::Keywords::DEFENDER)
            && matches(filter, seat, &|part| match part {
                Filter::Attacking => Some(true),
                Filter::Blocking => Some(false),
                part => printed(part, permanent, face, Zone::Battlefield),
            }) == Some(true)
    };
    pick(source, used, false, accepts).map(|(permanent, _)| permanent)
}

/// An untapped permanent of `seat`'s that `filter` accepts once it blocks.
pub(in crate::derive) fn blocker(
    source: &CardDef,
    seat: Seat,
    filter: Filter,
) -> Option<Permanent> {
    let accepts = |&(permanent, face): &(Permanent, &Face)| {
        face.types.contains(Types::CREATURE)
            && matches(filter, seat, &|part| match part {
                Filter::Attacking | Filter::Blocked | Filter::Unblocked => Some(false),
                Filter::Blocking => Some(true),
                part => printed(part, permanent, face, Zone::Battlefield),
            }) == Some(true)
    };
    pick(source, &|_| false, false, accepts).map(|(permanent, _)| permanent)
}

/// A tapped permanent that changes the controller's count. An enchantment
/// creature would increase both an enchantment count and a creature count,
/// so choose a card that changes only the printed filter's count.
pub(in crate::derive) fn counted_permanent(source: &CardDef, filter: Filter) -> Option<Permanent> {
    let alternatives = type_swapped(filter);
    let accepts = |&(permanent, face): &(Permanent, &Face)| {
        let applies = |f| {
            matches(f, P0, &|part| {
                printed(part, permanent, face, Zone::Battlefield)
            })
        };
        permanent.tapped
            && applies(filter) == Some(true)
            && alternatives
                .iter()
                .all(|&other| applies(other) == Some(false))
    };
    pick(source, &|_| false, true, accepts).map(|(permanent, _)| permanent)
}

/// Untapped permanents of player 0's that can pay a cost whose filter is `filter`: one for each
/// alternative of the filter that meets no other one, and that a filter with a neighbouring card
/// type refuses, such as an artifact that is no creature for "Tap an untapped artifact you
/// control".
pub(in crate::derive) fn payment(source: &CardDef, filter: Filter) -> Vec<Permanent> {
    let swapped = type_swapped(filter);
    let mut wanted: Vec<Filter> = exclusive_subjects(filter).collect();
    if wanted.is_empty() {
        wanted.push(filter);
    }
    let mut out: Vec<Permanent> = Vec::new();
    for wanted in wanted {
        let accepts = |&(permanent, face): &(Permanent, &Face)| {
            let applies = |f| {
                matches(f, P0, &|part| {
                    printed(part, permanent, face, Zone::Battlefield)
                })
            };
            applies(wanted) == Some(true)
                && (swapped.is_empty() || swapped.iter().any(|&f| applies(f) == Some(false)))
        };
        if let Some((permanent, _)) = pick(source, &|_| false, false, accepts)
            && !out.iter().any(|p| p.card == permanent.card)
        {
            out.push(permanent);
        }
    }
    out
}

fn permanent_card(source: &CardDef, permanent: Permanent) -> Option<&'static CardDef> {
    if permanent.token {
        source
            .tokens
            .iter()
            .copied()
            .find(|token| token.name == permanent.card)
    } else {
        CARDS.get(permanent.card)
    }
}

/// The cards a position may start with on the battlefield, but the Auras, which need something
/// to enchant: those with the fewest abilities first, then the cheapest, then by name. The
/// list is made once, because [`pick`] looks for a card in it several times for each card
/// that scenarios are generated for.
fn simplest_permanents() -> &'static [&'static CardDef] {
    static SIMPLEST: std::sync::OnceLock<Vec<&'static CardDef>> = std::sync::OnceLock::new();
    SIMPLEST.get_or_init(|| {
        let mut cards: Vec<_> = CARDS
            .cards()
            .iter()
            .chain(CARDS.from_store())
            .copied()
            .filter(|card| starts_alone(card.face(FaceIx::FRONT)))
            .collect();
        cards.sort_by_key(|card| {
            let face = card.face(FaceIx::FRONT);
            (face.abilities.len(), face.cost.mana_value(), card.name)
        });
        cards
    })
}

/// Whether a permanent with this face can start on the battlefield attached to nothing.
fn starts_alone(face: &Face) -> bool {
    is_permanent(face) && !face.subtypes.read(&Words::NONE).contains(Subtype::Aura)
}

fn pick(
    source: &CardDef,
    used: &impl Fn(&str) -> bool,
    can_tap: bool,
    matches: impl Fn(&(Permanent, &Face)) -> bool,
) -> Option<(Permanent, &'static Face)> {
    let eligible = |card: &'static CardDef, token: bool| {
        let face = card.face(FaceIx::FRONT);
        let permanent = if token {
            Permanent::token(card.name)
        } else {
            Permanent::new(card.name)
        };
        // The names are compared last: a scan of every card meets few that match.
        [Some(permanent), can_tap.then_some(permanent.tapped())]
            .into_iter()
            .flatten()
            .find(|&permanent| matches(&(permanent, face)))
            .filter(|_| card.name != source.name && !used(card.name))
            .map(|permanent| (permanent, face))
    };
    let alone = |card: &&'static CardDef| starts_alone(card.face(FaceIx::FRONT));
    // A prop can stand for any characteristic its contract fixes. A printed-only
    // characteristic, such as a supertype, falls back to the definition below.
    // A trait that only appears on a token the card creates falls back to `source.tokens`.
    props::ALL
        .iter()
        .filter_map(|prop| CARDS.get(prop.card))
        .filter(alone)
        .find_map(|card| eligible(card, false))
        .or_else(|| {
            simplest_permanents()
                .iter()
                .find_map(|card| eligible(card, false))
        })
        .or_else(|| {
            source
                .tokens
                .iter()
                .copied()
                .filter(alone)
                .filter_map(|token| eligible(token, true))
                .min_by_key(|(permanent, face)| {
                    (face.abilities.len(), face.cost.mana_value(), permanent.card)
                })
        })
}

/// Pick a graveyard card matching `filter`, preferring the opponent's graveyard and an
/// exclusive type match (such as a noncreature artifact over an artifact creature) so a
/// swapped `Types` leaf rejects it.
pub(in crate::derive) fn pick_graveyard_target(
    def: &CardDef,
    filter: Filter,
) -> Option<(Seat, &'static str)> {
    let candidates = || {
        props::ALL
            .iter()
            .filter_map(|prop| CARDS.get(prop.card))
            .chain(CARDS.cards().iter().copied())
    };
    let swapped = type_swapped(filter);
    for player in [P1, P0] {
        let fits = |card: &&CardDef| {
            card.name != def.name
                && matches(filter, player, &|part| {
                    printed(
                        part,
                        Permanent::new(card.name),
                        card.front(),
                        Zone::Graveyard,
                    )
                }) == Some(true)
        };
        let exclusive = |card: &&CardDef| {
            fits(card)
                && swapped.iter().all(|&alt| {
                    matches(alt, player, &|part| {
                        printed(
                            part,
                            Permanent::new(card.name),
                            card.front(),
                            Zone::Graveyard,
                        )
                    }) != Some(true)
                })
        };
        if let Some(card) = candidates()
            .find(exclusive)
            .or_else(|| candidates().find(fits))
        {
            return Some((player, card.name));
        }
    }
    None
}

#[path = "partners_search.rs"]
mod search;
pub(in crate::derive) use search::{library_matches, search_near_misses};

#[cfg(test)]
#[path = "partners_tests.rs"]
mod tests;
