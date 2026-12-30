//! Choose starting permanents whose printed characteristics exercise a definition's filters.

use vellum_card::words::Words;
use vellum_card::{
    CardDef, CastingOption, Condition, CounterKind, Face, Filter, Objects, Players, Seat, Stat,
    StatValue, TargetKind, Types, Zone,
};
use vellum_scenario::{P0, P1, Permanent};

use crate::CARDS;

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
    let mut changed = false;
    for filter in super::whole_filters(def) {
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
            | TargetKind::PermanentOrGraveyardCard
            | TargetKind::PermanentOrExiledCard
            | TargetKind::SpellPermanentOrGraveyardCard
            | TargetKind::SpellOrPermanent => Zone::Battlefield,
            TargetKind::GraveyardCard => Zone::Graveyard,
            TargetKind::ExiledCard => Zone::Exile,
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
/// the index and whether they are alternatives, `None` leaves the filter as it is. "Historic" is
/// an "any of" its three parts here, so each part gets an object that has it and no other.
fn rewrites(
    filter: Filter,
    rewrite: &impl Fn(&[Filter], usize, bool) -> Option<Option<Filter>>,
) -> Vec<Filter> {
    let (parts, any_of): (&[Filter], bool) = match filter {
        Filter::AnyOf(parts) => (parts, true),
        Filter::Historic => (&Filter::HISTORIC_PARTS, true),
        Filter::All(parts) => (parts, false),
        _ => return Vec::new(),
    };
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

/// Whether `filter` is "historic" or asks for it among other qualities.
pub(in crate::derive) fn names_historic(filter: Filter) -> bool {
    match filter {
        Filter::Historic => true,
        Filter::All(parts) => parts.contains(&Filter::Historic),
        _ => false,
    }
}

/// For each part of the "historic" that `filter` names, a card in a library, hand or graveyard
/// that `filter` accepts for that part alone: none for a filter that does not name it.
pub(in crate::derive) fn historic_cards(def: &CardDef, filter: Filter) -> Vec<&'static str> {
    if !names_historic(filter) {
        return Vec::new();
    }
    exclusive_subjects(filter)
        .filter_map(|only| library_matches(def, only, 1).first().copied())
        .collect()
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
            let wanted = |seat: Seat| Wanted {
                meets: Some(filter),
                misses: Some(narrow),
                types: None,
                seat,
                zone,
            };
            let accepts = |seat: Seat, (permanent, face): (Permanent, &Face)| {
                wanted(seat).accepts(permanent, face)
            };
            let find = |seat: Seat, can_tap: bool, used: &dyn Fn(&str) -> bool| {
                pick_wanted(def, &used, can_tap, wanted(seat))
            };
            changed |= add_one(
                def,
                battlefield,
                graveyards,
                (filter, zone),
                early,
                &accepts,
                &find,
            );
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
            let others: Vec<Filter> = filters
                .iter()
                .filter(|&&(_, other_zone, _)| other_zone == zone)
                .map(|&(other_filter, _, _)| other_filter)
                .collect();
            let find = |seat: Seat, can_tap: bool, used: &dyn Fn(&str) -> bool| {
                pick_near_miss(def, &used, can_tap, miss, &others, seat, zone)
            };
            changed |= add_one(
                def,
                battlefield,
                graveyards,
                (miss, zone),
                early,
                &wanted,
                &find,
            );
        }
    }
    changed
}

/// Finds a permanent for a player, tapped only if the flag lets it be, whose name the function
/// does not refuse.
type Find<'a> =
    dyn Fn(Seat, bool, &dyn Fn(&str) -> bool) -> Option<(Permanent, &'static Face)> + 'a;

/// Add one object that `wanted` accepts on a side `filter` can see, in `zone`, unless an
/// object there is one already. `find` looks for it among every card. Whether it added one.
fn add_one(
    def: &CardDef,
    battlefield: &mut [Vec<Permanent>; 2],
    graveyards: &mut [Vec<&'static str>; 2],
    (filter, zone): (Filter, Zone),
    early: bool,
    wanted: &impl Fn(Seat, (Permanent, &Face)) -> bool,
    find: &Find<'_>,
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
        // A token never rests in a graveyard. `find` looks at the tokens last, so one it gives
        // means that no card fits.
        if let Some((permanent, _)) = find(seat, can_tap, &used)
            && (zone == Zone::Battlefield || !permanent.token)
        {
            match zone {
                Zone::Battlefield => battlefield[seat.index()].push(permanent),
                _ => graveyards[seat.index()].push(permanent.card),
            }
            return true;
        }
    }
    false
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
    let anything = Wanted {
        meets: None,
        misses: None,
        types: None,
        seat,
        zone: Zone::Battlefield,
    };
    let positive = Wanted {
        meets: Some(filter),
        ..anything
    };
    let negative = Wanted {
        misses: Some(filter),
        ..anything
    };
    let existing = known().find(|&(permanent, face)| positive.accepts(permanent, face));
    let matching = existing.or_else(|| pick_wanted(def, used, can_tap, positive));
    let Some((permanent, face)) = matching else {
        // A pure controller predicate wants an example on the other player's board.
        let contrast = (matches(filter, seat, &|_| None) == Some(false)
            && !known().any(|(permanent, face)| negative.accepts(permanent, face)))
        .then(|| pick_wanted(def, used, can_tap, negative))
        .flatten()
        .map(|card| card.0);
        return [None, contrast];
    };

    let same_type = Wanted {
        types: Some(face.types),
        ..negative
    };
    let contrasting = if known().any(|(permanent, face)| same_type.accepts(permanent, face)) {
        None
    } else {
        let used = |name: &str| name == permanent.card || used(name);
        pick_wanted(def, &used, can_tap, same_type).or_else(|| {
            if known().any(|(permanent, face)| negative.accepts(permanent, face)) {
                return None;
            }
            pick_wanted(def, &used, can_tap, negative)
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

pub(crate) fn matches(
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
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::YouAndChosen
            | Players::YouAndThatPlayer
            | Players::YouAndAttacked
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::YouAnd(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::LeastLife
            | Players::Who(..)
            | Players::EachOther(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::Target(_)
            | Players::YouAndTarget(_) => None,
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
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(crate) fn printed(
    filter: Filter,
    permanent: Permanent,
    face: &Face,
    zone: Zone,
) -> Option<bool> {
    Some(match filter {
        // A permanent a position starts with is paired with nothing and owned by its controller.
        // A card that a player starts with is one, on the stack as well.
        Filter::Any
        | Filter::Unpaired
        | Filter::OwnedByController
        | Filter::RepresentedByCard => true,
        Filter::Types(types) => face.types.intersects(types),
        Filter::Supertypes(types) => face.supertypes.intersects(types),
        Filter::Historic => Filter::is_historic(face.types, face.supertypes, || {
            face.subtypes.read(&Words::NONE).contains(vellum_card::Subtype::Saga)
        }),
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
        Filter::ColorCount(n) => face.defined_colors().0.count_ones() == u32::from(n),
        Filter::Tapped => permanent.tapped,
        Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingAlone
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::GraveArrival(_)
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutPlusOneCounterOnThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        // A position starts with no permission to cast an exiled card.
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Suspected
        | Filter::Prepared
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::HasDisguise
        | Filter::HasMorph
        | Filter::HasUnearth
        | Filter::Modal
        | Filter::CastFrom(_)
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByAnother
        | Filter::EnchantedByYou
        // A permanent a position starts with is no spell.
        | Filter::Targets { .. }
        | Filter::Commander => false,
        Filter::Token => permanent.token,
        Filter::HasFlashback => face.casting.iter().any(|option| {
            matches!(
                option,
                CastingOption::Flashback { .. } | CastingOption::FlashbackMinX { .. }
            )
        }),
        Filter::HasForetell => face.abilities.iter().any(vellum_card::Ability::is_foretell),
        Filter::HasWarp => face
            .casting
            .iter()
            .any(|option| matches!(option, CastingOption::Warp { .. })),
        Filter::HasFreerunning => face.prints_keyword(vellum_card::CostKeyword::Freerunning),
        Filter::HasAdventure => face.has_adventure,
        Filter::EnchantsCreature => face.enchants_creature(),
        Filter::DoubleFaced => {
            !permanent.token
                && CARDS
                    .get(permanent.card)
                    .is_some_and(|card| card.shape.is_double_faced())
        }
        Filter::Named(name) => face.name == name,
        Filter::Stat {
            stat,
            cmp,
            value: value @ (StatValue::Number(_) | StatValue::Odd | StatValue::Even),
        } => {
            let change = permanent.counters.filter(|_| zone == Zone::Battlefield).map_or(
                0,
                |counters| match counters.kind {
                    CounterKind::PlusOne => i64::from(counters.count),
                    CounterKind::MinusOne => -i64::from(counters.count),
                    _ => 0,
                },
            );
            match stat {
                Stat::ManaValue => Some(i64::from(face.cost.mana_value())),
                Stat::Power => face.power.map(|power| i64::from(power) + change),
                Stat::BasePower => face.power.map(i64::from),
                Stat::BaseToughness => face.toughness.map(i64::from),
                Stat::Toughness => face.toughness.map(|toughness| i64::from(toughness) + change),
                Stat::PowerPlusToughness => (face.power.zip(face.toughness))
                    .map(|(power, toughness)| i64::from(power) + i64::from(toughness) + 2 * change),
                Stat::PowerParity => face
                    .power
                    .map(|power| (i64::from(power) + change).rem_euclid(2)),
            }
            .is_some_and(|have| match value {
                StatValue::Number(n) => cmp.holds_wide(have, i64::from(n)),
                _ => vellum_kernel::filter::parity_holds(have, cmp, value),
            })
        }
        Filter::ManaCostIs(costs) => face.has_mana_cost && costs.contains(&face.cost),
        Filter::ManaCostHasX => face.has_mana_cost && face.cost.x > 0,
        Filter::ManaCostHasColor(colors) => {
            vellum_kernel::filter::face_cost_has_color(face, colors.read(&Words::NONE))
        }
        Filter::HasPhyrexianMana => face.has_mana_cost && face.cost.phyrexian() > 0,
        Filter::InZone(expected) => zone == expected,
        Filter::Keywords(keywords) => face.keywords.contains(keywords),
        Filter::WithToxic => vellum_kernel::filter::prints_toxic(face),
        Filter::NoAbilities => vellum_kernel::filter::prints_no_abilities(face),
        Filter::HasActivatedAbility => vellum_kernel::filter::prints_activated_ability(face),
        Filter::HasNonManaActivatedAbility => {
            vellum_kernel::filter::prints_non_mana_activated_ability(face)
        }
        Filter::HasTapAbility => vellum_kernel::filter::prints_tap_ability(face),
        Filter::HasManaAbility => vellum_kernel::filter::prints_mana_ability(face),
        Filter::CouldProduceColorless => vellum_kernel::filter::prints_colorless_mana(face),
        Filter::HasDisturb => face.has_disturb(),
        Filter::HasEmbalm => face.has_embalm(),
        Filter::HasEternalize => face.has_eternalize(),
        Filter::HasKicker => vellum_kernel::filter::prints_kicker(face),
        Filter::HasMutate => face.has_mutate(),
        Filter::HasAwaken => face.has_awaken(),
        Filter::HasCycling => vellum_kernel::filter::prints_cycling(face),
        Filter::HasLevelUp => vellum_kernel::filter::prints_level_up(face),
        Filter::HasModular => vellum_kernel::filter::prints_modular(face),
        Filter::CommanderKeyword(keyword) => {
            vellum_kernel::filter::prints_commander_keyword(face, *keyword)
        }
        // Another object's colors, the spell's, or the other creatures of its controller.
        Filter::Stat { .. }
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
            | Filter::LeastOfController(..)
            | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
            | Filter::SharesCreatureTypeWith(_)
            | Filter::SharesColorWith(_)
            | Filter::SharesColorWithLibraryTop
            | Filter::SharesLandTypeWith(_)
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::OneOf(_)
        | Filter::SharesColorWithThis
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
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
        let wanted = Wanted {
            meets: Some(filter),
            misses: None,
            types: None,
            seat,
            zone: Zone::Battlefield,
        };
        pick_wanted(source, used, true, wanted).map(|(permanent, _)| (seat, permanent))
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
                Filter::Attacking | Filter::AttackingAlone => Some(true),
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

#[path = "partners_costs.rs"]
mod casting_costs;
pub(super) use casting_costs::{
    add_counted_sacrifices, add_counted_taps, add_return_costs, exiled_targets,
};

#[path = "partners_pick.rs"]
mod pick;
pub(in crate::derive) use pick::ask;
use pick::{Wanted, pick, pick_near_miss, pick_printed, pick_wanted};

#[path = "partners_search.rs"]
mod search;
pub(in crate::derive) use search::{
    library_matches, pick_graveyard_target, pick_unused_graveyard_target, search_near_misses,
};

#[cfg(test)]
#[path = "partners_tests.rs"]
mod tests;
